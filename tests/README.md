# Tests

None of the Rust tests need an Arcane server or real keys:

```bash
cargo test                         # everything
cargo test --test tool_dispatch    # one file
cargo nextest run --profile ci     # the way GitHub runs them
```

| File | What it checks |
|---|---|
| `cli_parse.rs` | The command line is read correctly |
| `tool_dispatch.rs` | Tool calls reach the service and give the right answer |
| `plugin_contract.rs` | The three plugins agree, have no version and no hooks, and setup works |
| `template_invariants.rs` | The scripts, recipes and docs that belong together are all there |
| `arcane-3.6-routes.txt` | The addresses of Arcane 3.6. `src/app_tests.rs` checks every action against it |
| `mcporter/test-mcp.sh` | The tools of a running server. It only reads |

Tests for one file of the program are beside it: `src/app.rs` has `src/app_tests.rs`.

[The page about tests](../docs/TESTING.md) says how to write one, and how to run the script
in `mcporter/`.
