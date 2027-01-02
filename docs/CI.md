---
title: "CI"
created: "2026-07-30"
updated: "2026-07-30"
doc_type: "guide"
status: "active"
owner: "rarcane"
audience:
  - "contributors"
  - "agents"
scope: "template"
source_of_truth: false
last_reviewed: "2026-05-15"
---

# CI

CI mirrors local quality gates so failures are reproducible before pushing.

## Local CI commands

```bash
just verify
just template-check
scripts/pre-release-check.sh
```

`just ci` delegates to `cargo xtask ci`, which runs formatting, clippy, tests, TOML checks, pattern checks, and audit when supporting tools are installed.

## GitHub workflows

Three workflows cover CI, Docker publishing, and releases:

### `.github/workflows/ci.yml`

Runs on push/PR to main:
- `rust`: format, MSRV `cargo check` and test build, `cargo clippy` with warnings denied,
  and `cargo nextest run --profile ci`, in one job to save Rust runner time
- `toml`: `taplo check` and `taplo fmt --check`
- `template`: generated docs, plugin layout and coupled files
- `audit`: `cargo deny check`
- `npm`: launcher tests and package contents

`rust`, `toml`, `audit` and `npm` call the shared workflows in
[dinglebear-ai/workflows](https://github.com/dinglebear-ai/workflows), pinned to a commit.

### `.github/workflows/docker-publish.yml`

Runs on push to main + tags:
- x86_64 Linux image build
- Push to `ghcr.io/dinglebear-ai/<repo>:latest` on main, `:<version>` on tags
- Trivy vulnerability scan
- SBOM generation
- MCP registry publish on version tags

### `.github/workflows/release-please.yml` and `release.yml`

Release-please creates a draft after the release PR merges. It invokes the
hosted reusable workflow with the exact release ID, tag and immutable source
commit. Native Linux x86_64, Windows x86_64 and macOS arm64 jobs build and
attest the binary and installer archive. The workflow stages those assets on
that draft ID, checks all six asset checksums and hosted build attestations,
publishes the exact npm tarball and verifies npm registry integrity before
finalizing the original draft. It does not change release notes or retag an
existing tag.

The normal build requires the workflow revision (`GITHUB_SHA`) to equal
the immutable release source. GitHub's OIDC attestation records the workflow
revision, not the checked-out commit. Keep main at the release PR merge commit
until the release workflow starts. If main advances before it starts, the
workflow stops before building rather than publishing mismatched provenance.
Retrying a newer main revision cannot repair that mismatch. Recover an existing
draft only if its original source-attested assets are already staged; otherwise
coordinate a fresh version release on main. Never move a tag or reset main.

Configure npm trusted publishing for `@dinglebear/rarcane` using:

- Organization: `dinglebear-ai`
- Repository: `rarcane`
- Workflow filename: `release-please.yml` (the caller of `release.yml`)
- Environment: leave empty; allow `npm publish`.

The npm job runs on a hosted Ubuntu runner and uses npm OIDC with the pinned
OIDC-capable CLI. No npm token or `npm whoami` preflight is needed. The GitHub
`RELEASE_PLEASE_TOKEN` still owns the release and draft assets. See
[npm trusted publishing](https://docs.npmjs.com/trusted-publishers/) for the
caller-workflow rule.

To recover a failed publication after all assets were staged, first verify the
original draft ID, exact release source SHA and migration/release notes. Use the
**release-please** workflow's manual dispatch on `main`, providing all three
recovery inputs:

```sh
gh workflow run release-please.yml --repo dinglebear-ai/rarcane --ref main \
  -f recover_tag=vX.Y.Z -f recover_source_ref=FULL_SOURCE_SHA \
  -f recover_release_id=NUMERIC_DRAFT_ID
```

This skips release-please and compilation, downloads only the existing draft
assets by ID, verifies their checksums and attestations against the original
source (including a draft still named `untagged-*` by GitHub), and publishes
the package only if that exact registry version is not
yet present. If it is present, the integrity must match the verified package.
It refuses moved tags, changed assets and source/version mismatches. Do not
create another draft or repoint an existing tag to a later workflow-fix commit.
Leave recovery fields empty to run normal release-please.

## nextest configuration

CI uses `cargo nextest` with a dedicated profile in `.config/nextest.toml`:

```toml
[profile.default]
fail-fast = false

[profile.ci]
fail-fast = true
retries = 2
```

## Release gate

`scripts/pre-release-check.sh` runs:

1. `cargo xtask patterns`
2. plugin layout validation
3. schema docs validation
4. template feature smoke tests
5. version sync
6. blob-size check
7. ASCII hygiene
8. `just verify`
9. `just build-plugin`

Use `--mcporter` when a server is running and live MCP integration should be included.

## TOML formatting

All repos require `taplo` for TOML formatting:

```bash
taplo format     # format
taplo check && taplo fmt --check  # CI check
```

Install: `cargo install taplo-cli` or `mise use taplo`.

`taplo.toml`:
```toml
[formatting]
align_entries = false
array_trailing_comma = true
array_auto_expand = true
array_auto_collapse = true
compact_arrays = true
compact_inline_tables = false
column_width = 100
indent_string = "  "
trailing_newline = true
allowed_blank_lines = 1
```

## Blob policy

Large artifacts are blocked unless allowlisted in `scripts/blob-size-allowlist.txt`. Plugin binaries are expected artifacts and are allowlisted.

## Release artifact distribution

Version tags (`v*`) trigger the release workflow, which builds release binaries and attaches them to the GitHub Release. The release workflow must **not** push generated binaries back to `main`. Local `just dist` / `cargo xtask dist` recipes are operator conveniences for preparing artifacts — they are not a CI write-back path.

Current archive names are `rarcane-x86_64.tar.gz` and
`rarcane-windows-x86_64.tar.gz`; each has a sibling `.sha256` file.

## CHANGELOG.md

Every repo keeps a `CHANGELOG.md` following [Keep a Changelog](https://keepachangelog.com/):

```markdown
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] — 2026-05-13

### Added
- Initial release
- MCP server with action-based tool dispatch
- CLI thin shim
- Bearer token + Google OAuth authentication
- Streamable HTTP + stdio transport
- Thin plugin setup hook plus binary-owned setup/repair
- Claude Code plugin with userConfig
```

Update `[Unreleased]` with every meaningful change. The release workflow promotes it to a versioned section on tag.

See `docs/PATTERNS.md` §21, §24, §29, §31, §34 for release artifacts, nextest, taplo, GitHub workflow, and changelog patterns.
