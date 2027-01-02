---
title: "Checks and releases"
created: "2026-07-30"
updated: "2027-01-02"
---

# Checks and releases

## Before you push

```bash
just verify           # format, Clippy, compile, tests
just template-check   # the rules for the code, the plugin, the tool contract, scripts
just ci               # most of what GitHub runs, in one go
```

`just ci` skips a check if its program, such as `taplo` or `cargo-audit`, isn't installed,
and says so.

## What GitHub runs

The files are in `.github/workflows/`. Most are short, and use the shared ones in
`dinglebear-ai/workflows`.

| File | When | What it does |
|---|---|---|
| `ci.yml` | Pull requests, and `main` | Format, Clippy and tests with Rust 1.99.1, the oldest version that must work. Also TOML, the rules for the code, the plugin, known security problems and the npm package |
| `repository-contract.yml` | Pull requests, and `main` | Checks that names, versions and descriptions agree in every file |
| `codeql.yml` | `main`, and every Wednesday | Looks for security problems |
| `dependabot-auto-merge.yml` | Pull requests of Dependabot | Merges small updates once the checks are green |
| `release-please.yml` | After `ci.yml` on `main` | Keeps a release pull request ready, and starts a release once it is merged |
| `release.yml` | Started by `release-please.yml`, or by hand to repair a release | Builds rarcane for Linux, Windows and Mac, and publishes the npm package |
| `docker-check.yml` | Pull requests that change the Docker files or the version | Builds the Docker image, starts the server in it and scans it, without publishing |
| `docker-publish.yml` | A release is published | Builds, scans and publishes the Docker image |
| `mcp-registry.yml` | A release is published | Updates the [MCP registry](MCP-REGISTRY-PUBLISH-GUIDE.md) |

On GitHub, the tests stop at the first failure and try a failed test up to 2 more times. On
your computer they run to the end, without a second try. The settings are in
`.config/nextest.toml`.

`ci.yml` also fails when files that belong together don't change together:

| If you change | Also change |
|---|---|
| `scripts/` | `scripts/README.md` |
| `plugins/rarcane/` | `docs/PLUGINS.md` |
| `src/mcp/schemas.rs` | `docs/MCP_SCHEMA.md` |
| `Justfile` | `lefthook.yml`, and the other way around |

A file of more than 512,000 bytes fails too, unless it is in
`scripts/blob-size-allowlist.txt`.

## Make a release

release-please writes `CHANGELOG.md` from the titles of merged pull requests, and collects the
changes in a pull request with the new version. Merging that does the rest:

1. release-please makes a draft release and its tag, and starts `release.yml` from that tag.
2. `release.yml` builds the programs, signs off where they came from, and adds them to the
   draft with their checksums.
3. It checks those files again and publishes the npm package.
4. It publishes the draft. That starts the Docker image and the MCP registry.

The tag is made in step 1, so the build always uses the commit of the release, also when
`main` has moved on. Never move a tag or reset `main`.

Each release has these files, each with a `.sha256` beside it:

| System | Program | Archive |
|---|---|---|
| Linux, x86_64 | `rarcane-linux-x86_64` | `rarcane-x86_64.tar.gz` |
| Windows, x86_64 | `rarcane-windows-x86_64.exe` | `rarcane-windows-x86_64.tar.gz` |
| Mac with Apple chip | `rarcane-macos-arm64` | `rarcane-macos-arm64.tar.gz` |

To check everything on your own computer first, run `just pre-release`. It runs the checks
of `just template-check`, compares versions and file sizes, looks for odd characters, runs
`just verify` and builds the program for the plugin.

## Repair a release that stopped halfway

If the files are on the draft but npm failed, don't build again. Find the number of the
draft, the full commit and the tag, and run:

```bash
gh workflow run release.yml --repo dinglebear-ai/rarcane --ref main \
  -f tag_name=vX.Y.Z -f source_ref=FULL_SOURCE_SHA \
  -f release_id=NUMERIC_DRAFT_ID -f recover_draft=true
```

It uses the files on the draft, checks where they came from, and publishes the npm package
if that version isn't out yet. It stops if a tag has moved, a file has changed or the version
doesn't match. Don't make a second draft, and don't point the tag at a later commit.

If the files aren't on the draft yet, open the run that failed on GitHub and choose
**Re-run failed jobs**. That works for `release-please.yml` and for `release.yml`.

## Publishing to npm

No npm password is stored anywhere. npm trusts this repo through
[trusted publishing](https://docs.npmjs.com/trusted-publishers/), set up for
`@dinglebear/rarcane` like this:

| Setting | Value |
|---|---|
| Organization | `dinglebear-ai` |
| Repository | `rarcane` |
| Workflow | `release.yml` |
| Environment | Empty |

npm looks at the workflow that starts the run. So `release-please.yml` starts `release.yml` as
a run of its own, and no other workflow may call it.

The drafts need the secret `RELEASE_PLEASE_TOKEN` in this repo.
