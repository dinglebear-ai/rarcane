---
title: "Rules for the code"
created: "2026-07-30"
updated: "2027-01-02"
---

# Rules for the code

These are the rules of this repo. `cargo xtask patterns` checks many of them.

The long catalog that used to be here belongs to the base for building servers like this
one, and lives in [soma](https://github.com/dinglebear-ai/soma/blob/main/docs/PATTERNS.md).
Change a rule that all servers share there, and keep this page to what holds for rarcane.

## What goes where

- All decisions live in `src/app.rs`. `src/mcp/tools.rs` and `src/cli.rs` only read their
  input, call the service and pass the answer on.
- Everything an app can do must also work on the command line, and the other way around. The
  exceptions are `elicit_name` and `scaffold_intent`, which ask questions in the app, and
  `serve`, `mcp`, `doctor`, `watch` and `setup`, which are about rarcane itself.
- rarcane must not get its own web API or web page. Arcane has both.
- Use `foo.rs` beside a folder `foo/`, never `foo/mod.rs`.
- Tests live in a file of their own: `src/app.rs` goes with `src/app_tests.rs`.
- Keep files small. The checker warns about files that grow long, and fails above a hard
  limit.

## Safety

- On a network, rarcane must not start without a password, sign-in or an explicit
  `RARCANE_NOAUTH=true`.
- Everything that can lose data must need a `confirm`.
- Keys and passwords must not appear in input, answers, logs, docs or examples. In the
  plugin's settings they must have `"sensitive": true`.
- `.env` files must not be committed. `scripts/block-env-commits.sh` stops you.

## Answers

- An app can only read so much. No answer is longer than 40,000 bytes, and lists take
  `limit` and `offset`.
- Keep the names of fields stable, because apps rely on them.
- An error says what failed, why, and what to do.
- `arcane_help` must work without a permission.

## The plugin

- Plugin files must not have a `version`. The marketplace uses the commit.
- The plugin must not have hooks: no `hooks/` folder and no `hooks` field.
- `AGENTS.md` and `GEMINI.md` must be symlinks to the `CLAUDE.md` beside them.

Setup is a command that you run yourself:

```bash
<binary> setup plugin-hook
<binary> setup plugin-hook --no-repair
```

Here, `<binary>` is `rarcane`. The first one repairs what it can, and the second one only
looks. Both copy rarcane into `~/.local/bin` and answer in JSON with `exit_policy`,
`blocking_failures`, `advisory_failures`, `ran_repair` and `no_repair`. The command fails
only if something in `blocking_failures` is left.

## Check it

```bash
cargo xtask patterns            # errors fail, warnings don't
cargo xtask patterns --strict   # warnings fail too
```
