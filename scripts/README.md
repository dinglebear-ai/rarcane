# Scripts

Small programs that help with this repo. Run them from the main folder. Where there is a
`just` recipe, use that.

## Checks

| Script | Recipe | What it does |
|---|---|---|
| `validate-plugin-layout.sh` | `just validate-plugin` | Checks the three plugins: they agree, hide secrets, and have no version and no hooks |
| `check-schema-docs.py` | `just schema-docs-check` | Checks that `docs/MCP_SCHEMA.md`, the README, the help and the skill name every group. `--write` makes the file again |
| `check-scaffold-intent-contract.py` | `just scaffold-contract-check` | Checks the JSON plan and its examples in `docs/contracts/` |
| `check-coupled-files.sh` | `just coupled-files-check` | Fails when one of two files that belong together changed alone. [The list](../docs/CI.md#what-github-runs) |
| `check-version-sync.sh` | | Checks that every file has the same version |
| `cargo-version.py` | | Prints the version from `Cargo.toml`. Other scripts use it |
| `check-file-size.sh` | `just file-size-check` | Checks that code files don't grow too long |
| `check-blob-size.py` | `just blob-size-check` | Stops very large files. `blob-size-allowlist.txt` lists the allowed ones |
| `asciicheck.py`, `run-ascii-check.sh` | `just ascii-check` | Finds odd characters, such as curly quotes. `just ascii-fix` replaces them |
| `block-env-commits.sh` | | Stops a commit that has an `.env` file. Only `.env.example` may pass |
| `test-template-features.sh` | `just template-features` | Tries several of these checks, to see that they work |
| `check-dependency-updates.sh` | `just deps-check` | Lists libraries with newer versions. Changes nothing |
| `check-plugin-hook-contract.py` | | Compares `setup plugin-hook` across the Dinglebear servers, if you have them side by side |
| `pre-release-check.sh` | `just pre-release` | Runs what a release needs. `--skip-verify`, `--skip-build-plugin` and `--mcporter` change the list |
| `kache-gate.sh`, `kache-gate-selftest.sh` | | Fails a build on GitHub when the cache for compiling has stopped helping |

## With a running server

| Script | Recipe | What it does |
|---|---|---|
| `test-mcp-auth.sh` | `just auth-smoke` | Checks that a missing and a wrong password are refused and the right one works. Needs `--token` or `RARCANE_MCP_TOKEN`. Name another server with `--url` |
| `check-runtime-current.sh` | `just runtime-current` | Says whether the running server is the version you built. `--mode systemd` or `--mode docker` picks where to look |
| `repair.sh` | `just repair` | Stops rarcane, builds it again and starts it, with systemd or Docker |
| `generate-cli.sh` | `just generate-cli` | Makes a command-line program from the tools, with [mcporter](https://github.com/openclaw/mcporter). It looks for the server on port 40060. The result contains your password, so don't share it |

## Install and update

| Script | Recipe | What it does |
|---|---|---|
| `install.sh` | | Downloads rarcane, checks it and puts it in `~/.local/bin` |
| `bump-version.sh` | | Sets a new version in every file, such as `bump-version.sh patch`. Releases do this by themselves |
| `sync-cargo.sh` | | Copies `Cargo.lock` into a plugin's data folder |
| `refresh-docs.sh` | | Downloads copies of other projects' docs into `docs/references/`, which git ignores. `--dry-run` only says what it would do |

`install.sh` takes `INSTALL_DIR` for another folder and `ARCANE_RMCP_VERSION` for another
version.

When you add or change a script, change this page too. A check fails if you don't.
