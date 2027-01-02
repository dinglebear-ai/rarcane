# xtask

Small programs that help with this repo. Run them from any folder with
`cargo xtask <command>`, or with the `just` recipe of the same name.

| Command | What it does |
|---|---|
| `ci` | Runs the checks: format, Clippy, tests, TOML, rules, test files, known security problems. Stops at the first failure |
| `patterns` | Checks the [rules for the code](../docs/PATTERNS.md). `--strict` fails on warnings, `--json` is for other programs |
| `check-test-siblings` | Checks that each file with tests has them in a file of its own, such as `app_tests.rs` |
| `check-env` | Lists which settings are set. It requires none, so use `rarcane doctor` to find what is missing |
| `symlink-docs` | Makes `AGENTS.md` and `GEMINI.md` links next to each `CLAUDE.md` |
| `dist` | Builds rarcane for use, and copies it to `bin/` |

`ci` skips `taplo` and `cargo-audit` if you don't have them, and uses `cargo test` if
`cargo-nextest` is missing.

## Add a command

1. Write a function that returns `Result<()>` in `src/main.rs`.
2. Add it to the `match` in `main()` and to `print_help()`.
3. Add a recipe to the `Justfile` if people will use it often. Then `lefthook.yml` has to
   change too, or a check on GitHub fails.
4. Add it to the table above.
