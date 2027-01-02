# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

<!-- TEMPLATE: When releasing, move items from [Unreleased] to a new version section.
               Format: ## [X.Y.Z] — YYYY-MM-DD
               Use Added / Changed / Deprecated / Removed / Fixed / Security headers. -->

## [0.7.0](https://github.com/dinglebear-ai/rarcane/compare/v0.6.0...v0.7.0) (2027-01-02)


### Added

* add a logo, tool icons and store pictures ([#65](https://github.com/dinglebear-ai/rarcane/issues/65)) ([0d4119b](https://github.com/dinglebear-ai/rarcane/commit/0d4119b99d430b91ec4497d5baa96de6a62764f8))
* align arcane npm launcher naming ([3f44bec](https://github.com/dinglebear-ai/rarcane/commit/3f44becf93eaa8ebb8b7892225e5172ecc58acf2))
* Arcane 3.6 operation coverage and native Apple Silicon releases ([#59](https://github.com/dinglebear-ai/rarcane/issues/59)) ([d733cd8](https://github.com/dinglebear-ai/rarcane/commit/d733cd840aefc01a49aaa2b14b7b157abb5bc01a))
* **release:** publish canonical MCP Registry metadata ([#43](https://github.com/dinglebear-ai/rarcane/issues/43)) ([6110632](https://github.com/dinglebear-ai/rarcane/commit/61106320ae9f559a3afde56e42fe77175aca09a3))


### Fixed

* address lavra review findings ([56d53d8](https://github.com/dinglebear-ai/rarcane/commit/56d53d84156839c15659d985209785c4c54dbac7))
* build native Windows and verify native Mac releases ([#61](https://github.com/dinglebear-ai/rarcane/issues/61)) ([7646389](https://github.com/dinglebear-ai/rarcane/commit/76463893aa9e7ec92fa1f47fbe3789996dce0a76))
* build the Docker image again, and wait longer for npm ([#71](https://github.com/dinglebear-ai/rarcane/issues/71)) ([0a04702](https://github.com/dinglebear-ai/rarcane/commit/0a047024b5a9687497cfe53583386b50d09046bf))
* **ci:** allow cold multi-arch image builds ([061b30b](https://github.com/dinglebear-ai/rarcane/commit/061b30bc10f6d1176672333830f450f2e721775e))
* **ci:** preserve existing Kache config ([#42](https://github.com/dinglebear-ai/rarcane/issues/42)) ([09aa792](https://github.com/dinglebear-ai/rarcane/commit/09aa79287d3f14aec7891e7a28c826cdb9a05855))
* **ci:** repair invalid action pins ([5115543](https://github.com/dinglebear-ai/rarcane/commit/511554333f5b40f81e5937e192c2eb60f689d993))
* **ci:** switch OpenWiki to local openai-compatible proxy ([6f557a3](https://github.com/dinglebear-ai/rarcane/commit/6f557a3dcf460cda5d12b21390f8963aa225baea))
* **ci:** upgrade Trivy scanner action ([eddf4ca](https://github.com/dinglebear-ai/rarcane/commit/eddf4ca44fc72e73e57f6bfa43a5a092c1908294))
* **compose:** bind MCP to trusted interfaces ([#45](https://github.com/dinglebear-ai/rarcane/issues/45)) ([e9a10d3](https://github.com/dinglebear-ai/rarcane/commit/e9a10d339d3d46cf755091cb4eaf8fb6abfb559a))
* **docker:** isolate multi-arch cargo caches ([38e281a](https://github.com/dinglebear-ai/rarcane/commit/38e281a26476bf55a6f4b7b629a57a3cd2630784))
* let the Docker files start, and keep your settings in setup repair ([#69](https://github.com/dinglebear-ai/rarcane/issues/69)) ([34dedcd](https://github.com/dinglebear-ai/rarcane/commit/34dedcdf90ef42c62277b1900052eb5c126aaf3a))
* **mcp:** use DNS-only Registry publisher ([#44](https://github.com/dinglebear-ai/rarcane/issues/44)) ([db009ab](https://github.com/dinglebear-ai/rarcane/commit/db009ab37c90da71b6a93bfa5751d0e3c793eb66))
* migrate MCP models to rmcp 2.2 ([a65ed85](https://github.com/dinglebear-ai/rarcane/commit/a65ed8532baf070f77180c6b9f4416fd2bf72a2d))
* **plugin:** align manifest repository URLs and contract test with the real repo name ([3b1a004](https://github.com/dinglebear-ai/rarcane/commit/3b1a0043a84dcca51a4ab7745999ad3af1c71dd6))
* **plugin:** stop the monitor command referencing ${user_config.*} ([a4bfa41](https://github.com/dinglebear-ai/rarcane/commit/a4bfa41122cab5241c6085ab26f55943a278c508))
* publish npm launcher as @dinglebear/rarcane ([ad4a6f6](https://github.com/dinglebear-ai/rarcane/commit/ad4a6f65a10ba0ad9da68d442211030ad30779b0))
* **release:** accept native Windows checksum binary marker ([#64](https://github.com/dinglebear-ai/rarcane/issues/64)) ([acae50c](https://github.com/dinglebear-ai/rarcane/commit/acae50ccfe45372aa2ae5d426118c075d1052981))
* **release:** install Windows archive tool ([16d5873](https://github.com/dinglebear-ai/rarcane/commit/16d58738cc2db3137de2303bfbdebe6f85fc6e6d))
* **release:** install Windows archive tool ([5e969ef](https://github.com/dinglebear-ai/rarcane/commit/5e969ef6fc87123e5d87006844f12824485ff4e4))
* **release:** install Windows assembler ([361f045](https://github.com/dinglebear-ai/rarcane/commit/361f0458ca438df50606af92f451d1ee446028ee))
* **release:** make draft publishing source-safe ([edc7380](https://github.com/dinglebear-ai/rarcane/commit/edc7380dd567de9c0ad6dbc392d560d62096c72f))
* **release:** synchronize npm lock metadata ([ccaec69](https://github.com/dinglebear-ai/rarcane/commit/ccaec69112093da8166bf8a39f6384ad60911e63))
* **release:** synchronize server registry metadata ([fdbe902](https://github.com/dinglebear-ai/rarcane/commit/fdbe90219a227e38392f140e88ff3756c711d4f9))
* **release:** use draft owner token ([e07a3a2](https://github.com/dinglebear-ai/rarcane/commit/e07a3a2d54e001ee7470cdef5ffb3e399d63ba64))
* **release:** use draft owner token ([0809d14](https://github.com/dinglebear-ai/rarcane/commit/0809d142ddbb8c3ad6bcf1c971f69c7659a48892))
* remediate comprehensive repository review ([de496d1](https://github.com/dinglebear-ai/rarcane/commit/de496d104a632feedcec0818256ac9fa698f94a3))
* remediate comprehensive review findings ([5e6398d](https://github.com/dinglebear-ai/rarcane/commit/5e6398d96560c8f498e42059cc937447d32aef92))
* route rust builds through sccache wrapper ([e9ceeb1](https://github.com/dinglebear-ai/rarcane/commit/e9ceeb17e59d45a512ae66c7d930a63d86cacc14))
* update vulnerable cmov dependency ([b6bda37](https://github.com/dinglebear-ai/rarcane/commit/b6bda37a9457ee34c6e2b579902189214fa4a7a0))
* validate staged npm release assets ([1c5a787](https://github.com/dinglebear-ai/rarcane/commit/1c5a7877f26278b404168520ae00d662de698e2b))

## [0.6.0](https://github.com/dinglebear-ai/rarcane/compare/v0.5.0...v0.6.0) (2027-01-02)


### Added

* add a logo, tool icons and store pictures ([#65](https://github.com/dinglebear-ai/rarcane/issues/65)) ([0d4119b](https://github.com/dinglebear-ai/rarcane/commit/0d4119b99d430b91ec4497d5baa96de6a62764f8))


### Fixed

* build the Docker image again, and wait longer for npm ([#71](https://github.com/dinglebear-ai/rarcane/issues/71)) ([0a04702](https://github.com/dinglebear-ai/rarcane/commit/0a047024b5a9687497cfe53583386b50d09046bf))
* let the Docker files start, and keep your settings in setup repair ([#69](https://github.com/dinglebear-ai/rarcane/issues/69)) ([34dedcd](https://github.com/dinglebear-ai/rarcane/commit/34dedcdf90ef42c62277b1900052eb5c126aaf3a))
* **release:** accept native Windows checksum binary marker ([#64](https://github.com/dinglebear-ai/rarcane/issues/64)) ([acae50c](https://github.com/dinglebear-ai/rarcane/commit/acae50ccfe45372aa2ae5d426118c075d1052981))

## [Unreleased]

### Fixed

- The install script works when you pipe it from `curl` into `bash`, as the README says. It stopped with "unbound variable".
- `docker-compose.prod.yml` opens the port for your own computer, or at `RARCANE_MCP_BIND_ADDRESS`. It used two addresses that Docker refuses on any other computer.
- `docker-compose.yml` starts again.
- `setup repair` changes only its own settings in `.env`. It used to drop every other line, such as `RARCANE_MCP_ALLOWED_HOSTS`.
- `setup check` no longer asks for a password when only your own computer can reach rarcane.
- `doctor` no longer fails because `rarcane` isn't in PATH. It isn't needed there with npx or Docker.
- Sign-in with Google reads its settings from `config.toml` too.
- New sign-ins are kept in `~/.rarcane`. Files that an older version left in `~/.labby` stay in use.

## [0.5.0](https://github.com/dinglebear-ai/rarcane/compare/v0.4.4...v0.5.0) (2027-01-01)


### Added

* Arcane 3.6 operation coverage and native Apple Silicon releases ([#59](https://github.com/dinglebear-ai/rarcane/issues/59)) ([d733cd8](https://github.com/dinglebear-ai/rarcane/commit/d733cd840aefc01a49aaa2b14b7b157abb5bc01a))
* **release:** publish canonical MCP Registry metadata ([#43](https://github.com/dinglebear-ai/rarcane/issues/43)) ([6110632](https://github.com/dinglebear-ai/rarcane/commit/61106320ae9f559a3afde56e42fe77175aca09a3))


### Fixed

* build native Windows and verify native Mac releases ([#61](https://github.com/dinglebear-ai/rarcane/issues/61)) ([7646389](https://github.com/dinglebear-ai/rarcane/commit/76463893aa9e7ec92fa1f47fbe3789996dce0a76))
* **ci:** preserve existing Kache config ([#42](https://github.com/dinglebear-ai/rarcane/issues/42)) ([09aa792](https://github.com/dinglebear-ai/rarcane/commit/09aa79287d3f14aec7891e7a28c826cdb9a05855))
* **compose:** bind MCP to trusted interfaces ([#45](https://github.com/dinglebear-ai/rarcane/issues/45)) ([e9a10d3](https://github.com/dinglebear-ai/rarcane/commit/e9a10d339d3d46cf755091cb4eaf8fb6abfb559a))
* **mcp:** use DNS-only Registry publisher ([#44](https://github.com/dinglebear-ai/rarcane/issues/44)) ([db009ab](https://github.com/dinglebear-ai/rarcane/commit/db009ab37c90da71b6a93bfa5751d0e3c793eb66))
* **plugin:** align manifest repository URLs and contract test with the real repo name ([3b1a004](https://github.com/dinglebear-ai/rarcane/commit/3b1a0043a84dcca51a4ab7745999ad3af1c71dd6))
* **plugin:** stop the monitor command referencing ${user_config.*} ([a4bfa41](https://github.com/dinglebear-ai/rarcane/commit/a4bfa41122cab5241c6085ab26f55943a278c508))
* publish npm launcher as @dinglebear/rarcane ([ad4a6f6](https://github.com/dinglebear-ai/rarcane/commit/ad4a6f65a10ba0ad9da68d442211030ad30779b0))

## [Unreleased]

### Added

- Add a logo, a README banner and an icon for every kind of tool. MCP apps now show them for the server and its tools.
- Advertise 144 individual operation schemas, retaining explicit legacy MCP dispatch.
- Refresh compatible dependencies including RMCP 3.17.1 and Rust 1.99.1.
- Align the authorization library with the fleet; OAuth now requires a persistent token-encryption key.
- Add native Apple Silicon releases and shared Claude/Codex plugin discovery.
- 63 Arcane 3.6 actions, including jobs, activities, events, backups, updater, Swarm, resource counts and confirmed lifecycle controls.
- Default to agent routes and fixed lifecycle commands. Older servers can use `RARCANE_LEGACY_API=true`.
- Handle bounded JSON progress streams and report errors or missing completion markers. Accept image references as an alternative to resource IDs.

### Fixed

- Keep Cargo Deny on the Rust toolchain baked into its isolated action image so offline runner jobs do not attempt a network install.

### Changed

- Relicense Dinglebear-owned original work under AGPL-3.0-only and document separate commercial licensing; third-party material retains its original terms.
- Bind the production MCP port only to DEVHOST's Tailscale and LAN addresses instead of every host interface.

## [0.4.4](https://github.com/jmagar/rarcane/compare/v0.4.3...v0.4.4) (2026-07-18)


### Fixed

* **release:** install LLVM archive tooling and NASM for Windows artifacts ([16d5873](https://github.com/jmagar/rarcane/commit/16d58738cc2db3137de2303bfbdebe6f85fc6e6d))
* **release:** use the draft-owner token for asset staging and finalization ([e07a3a2](https://github.com/jmagar/rarcane/commit/e07a3a2d54e001ee7470cdef5ffb3e399d63ba64))

## [0.4.3](https://github.com/jmagar/rarcane/compare/v0.4.2...v0.4.3) (2026-07-18)

### Fixed

* Build draft releases from an explicit source commit instead of a tag that does not exist yet.
* Keep npm, Cargo, and MCP registry versions synchronized and fail closed on drift.
* **ci:** allow cold multi-arch image builds ([061b30b](https://github.com/jmagar/rarcane/commit/061b30bc10f6d1176672333830f450f2e721775e))
* **ci:** repair invalid action pins ([5115543](https://github.com/jmagar/rarcane/commit/511554333f5b40f81e5937e192c2eb60f689d993))
* **ci:** upgrade Trivy scanner action ([eddf4ca](https://github.com/jmagar/rarcane/commit/eddf4ca44fc72e73e57f6bfa43a5a092c1908294))
* **docker:** isolate multi-arch cargo caches ([38e281a](https://github.com/jmagar/rarcane/commit/38e281a26476bf55a6f4b7b629a57a3cd2630784))

## [0.4.2](https://github.com/jmagar/rarcane/compare/v0.4.1...v0.4.2) (2026-07-18)


### Fixed

* address lavra review findings ([56d53d8](https://github.com/jmagar/rarcane/commit/56d53d84156839c15659d985209785c4c54dbac7))
* migrate MCP models to rmcp 2.2 ([a65ed85](https://github.com/jmagar/rarcane/commit/a65ed8532baf070f77180c6b9f4416fd2bf72a2d))
* remediate comprehensive repository review ([de496d1](https://github.com/jmagar/rarcane/commit/de496d104a632feedcec0818256ac9fa698f94a3))
* remediate comprehensive review findings ([5e6398d](https://github.com/jmagar/rarcane/commit/5e6398d96560c8f498e42059cc937447d32aef92))
* route rust builds through sccache wrapper ([e9ceeb1](https://github.com/jmagar/rarcane/commit/e9ceeb17e59d45a512ae66c7d930a63d86cacc14))
* update vulnerable cmov dependency ([b6bda37](https://github.com/jmagar/rarcane/commit/b6bda37a9457ee34c6e2b579902189214fa4a7a0))
* validate staged npm release assets ([1c5a787](https://github.com/jmagar/rarcane/commit/1c5a7877f26278b404168520ae00d662de698e2b))

### Changed

* Published the npm launcher at `0.4.2`.

## [Unreleased]

### Changed

- Reconciled the active documentation with the MCP + CLI upstream-client
  architecture; removed stale REST, Web, and OpenAPI claims.
- Pattern checks now fail closed on file-read and directory-traversal errors.
- Corrected setup, deployment, observability, OAuth topology, and prompt guidance.

## [0.4.1] — 2026-07-18

### Changed

- Published the Rust crate and binary metadata at `0.4.1`.
- Replaced the original greeting/echo scaffold with the Arcane domain action
  registry and MCP/CLI dispatch surface.

## [0.4.0] — 2026-05-14

### Added

- `.github/workflows/codeql.yml` — CodeQL SAST analysis on push to main and weekly scheduled scan; results surface in the GitHub Security tab.
- `.github/workflows/cargo-deny.yml` — license compliance, duplicate dependency, advisory, and source checks via `cargo-deny`.
- `.github/workflows/msrv.yml` — compiles against the declared `rust-version` to catch MSRV regressions early.

## [0.3.0] — 2026-05-14

### Added

- `src/cli/watch.rs` — `rarcane watch` subcommand for live file-system monitoring.
- `plugins/rarcane/monitors/` — plugin monitor definitions for event-driven automation.
- `plugins/rarcane/gemini-extension.json` — Gemini extension manifest for multi-platform plugin distribution.
- `.github/dependabot.yml` + `.github/workflows/dependabot-auto-merge.yml` — automated dependency updates with auto-merge for minor/patch bumps.
- `scripts/asciicheck.py`, `scripts/check-blob-size.py`, `scripts/check-dependency-updates.sh`, `scripts/check-file-size.sh`, `scripts/check-runtime-current.sh`, `scripts/validate-plugin-layout.sh`, `scripts/blob-size-allowlist.txt` — repository validation and quality scripts.
- `tests/plugin_contract.rs` — plugin contract integration tests.
- `docs/PLUGINS.md` — documentation for the plugin system and distribution model.
- `plugins/README.md`, `plugins/rarcane/README.md`, `plugins/rarcane/CLAUDE.md` — plugin-level documentation and agent guidance.
- `xtask/README.md`, `tests/README.md`, and `scripts/README.md` — focused automation and test documentation.
- `.claude/` — Claude Code project settings for agent-assisted development.

### Changed

- `plugins/rarcane/hooks/plugin-setup.sh` — significant simplification; reduced from ~500 to ~50 lines by extracting reusable logic and removing duplication.
- `Justfile` — expanded with additional recipes covering plugin validation, script checks, and workflow shortcuts.
- `lefthook.yml` — pre-commit hook additions aligned with new script suite.
- `AGENTS.md`, `CLAUDE.md` — updated agent and AI tooling guidance to reflect current project structure.
- `README.md`, `docs/PATTERNS.md` — documentation refreshed for new scripts and plugin layout.

## [0.2.0] — 2026-05-14

### Changed

- Split HTTP server/auth wiring into `src/server.rs` and `src/server/routes.rs`; `src/mcp/` contains MCP protocol concerns.
- `mcp/rmcp_server.rs` and `mcp/tools.rs` now import `AppState`/`AuthPolicy` from `crate::server` instead of `super`.
- `allowed_origins` visibility widened from `pub(super)` to `pub` to support cross-module access from `server/routes.rs`.
- Updated `src/lib.rs` and `src/main.rs` to reflect the server module layout.

### Added

- `deny.toml` — `cargo-deny` configuration enforcing license allowlist, banning `openssl`/`openssl-sys`, denying yanked crates, and restricting dependency sources to crates.io and `github.com/jmagar/lab.git`. RUSTSEC-2023-0071 acknowledged with rationale.
- `.git/hooks/pre-commit` — enforces the no-`mod.rs` rule at commit time; blocks any staged `mod.rs` file with a clear error message.
- `docs/PATTERNS.md` updated: §1/§1a module layouts reflect new `server`/`api` structure with all `mod.rs` references removed; §5 auth section headers updated; §45 No mod.rs section now includes the git hook script; §A1/§A2 advanced patterns updated to match actual file locations.

### Removed

- `src/mcp/routes.rs` — moved to `src/server/routes.rs`.
- Several obsolete scripts: `backup.sh`, `check-runtime-current.sh`, `plugin-setup.sh`, `reset-db.sh`, `smoke-test.sh`, `test-check-runtime-current.sh`, `validate-marketplace.sh`.
- `docs/server-json-guide.md` — content superseded by `docs/MCP-REGISTRY-PUBLISH-GUIDE.md`.

## [0.1.0] — 2026-05-13

### Added

- Layered architecture: `ArcaneClient` (transport) → `ArcaneService` (business logic) → MCP/CLI shims
- Action-based dispatch: single `rarcane` MCP tool with `action` parameter routing
- Both transports: Streamable HTTP (`rarcane serve`) and stdio (`rarcane mcp`)
- Bearer token authentication via `RARCANE_MCP_TOKEN`
- Google OAuth authentication via `RARCANE_MCP_AUTH_MODE=oauth` (issues RS256 JWTs)
- Loopback/no-auth mode for local development
- MCP resources: exposes tool schema at `rarcane://schema/mcp-tool`
- MCP prompts: `quick_start` prompt
- CLI with `status`, `help`, and generic Arcane `call` commands
- Test helpers: `loopback_state()` and `bearer_state()` for credential-free integration tests
- `AuthPolicy` enum making auth choice explicit at construction time
- CORS, Host header validation, request body size limiting built-in
- `resolve_auth_policy_kind()` — refuses to bind `0.0.0.0` without auth (Pattern §27)
- `default_data_dir()` — detects container vs bare-metal, returns `/data` or `~/.rarcane`
- `entrypoint.sh` — Docker entrypoint with permission setup and privilege drop to UID 1000
- `xtask` crate with `dist`, `ci`, `symlink-docs`, `check-env` commands
- `.config/nextest.toml` — nextest configuration with `default` and `ci` profiles
- `taplo.toml` — TOML formatter configuration
- `lefthook.yml` — minimal pre-commit hooks (diff_check, toml_fmt, env_guard)
- `.github/workflows/ci.yml` — CI: fmt, clippy, nextest, taplo, audit, gitleaks
- `.github/workflows/docker-publish.yml` — multi-platform Docker build + Trivy scan
- `.github/workflows/release.yml` — release binaries for linux/amd64 and linux/arm64
- `config.rarcane.toml` — fully annotated config template
- `.env.rarcane` — documented secrets template
- `CHANGELOG.md` following Keep a Changelog format
- Workspace structure: root crate + `xtask/` member
- `symlink-docs` and `symlink-docs-inline` Justfile recipes
