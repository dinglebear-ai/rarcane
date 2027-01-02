---
title: "Tests"
created: "2026-07-30"
updated: "2027-01-02"
---

# Tests

None of these need an Arcane server:

```bash
just verify           # format, Clippy, compile, tests
just template-check   # the rules for the code, the plugin, the tool contract, scripts
```

Or one at a time:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test            # or `cargo nextest run`, which GitHub uses
npm test --prefix packages/arcane-rmcp
```

`cargo test --lib v3_contract` checks the address of every action against
`tests/arcane-3.6-routes.txt`. [The tests README](../tests/README.md) says what each file
checks.

## Write a test

- Check the values in the answer. "There was no error" proves nothing about the service.
- Test as low as you can: the command line in `tests/cli_parse.rs`, the service in
  `src/app_tests.rs` or `tests/tool_dispatch.rs`, and HTTP only for what is about HTTP.
- `rarcane::testing::loopback_state()` and `bearer_state(token)` give you a server without
  real keys. Nothing answers at the address it uses, so a test can't change anything.
- Tests that need private parts of `src/foo.rs` go in `src/foo_tests.rs`.

## Try it against a running server

`tests/mcporter/test-mcp.sh` uses [mcporter](https://github.com/openclaw/mcporter), a
command that talks to MCP servers. It only reads. Start rarcane in one window:

```bash
just dev
```

And run the script in another. It looks for port 40060 by itself, so name the right one:

```bash
RARCANE_MCP_PORT=40110 bash tests/mcporter/test-mcp.sh
```

It checks `status`, `help` and the description of the tools. The check of the description
fails for now: it still expects the one tool that rarcane used to have. With `RARCANE_MCP_TOKEN` set, it
also checks that a missing and a wrong password are refused. It writes what it did to
`/tmp/test-mcp.<time>.log`.

To check only the password of a server on a network:

```bash
scripts/test-mcp-auth.sh --url http://192.168.1.5:40110/mcp --token <token>
```

## Before you commit

`just install-hooks` adds checks that run at each commit and take about a second: leftover
merge marks, TOML format, `.env` files and files that are too long. The slow checks run on
GitHub. `just uninstall-hooks` removes them.

`just --list` shows every recipe.
