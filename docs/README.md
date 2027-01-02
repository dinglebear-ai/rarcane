---
title: "Rarcane docs"
created: "2026-07-30"
updated: "2027-01-02"
---

# Rarcane docs

rarcane lets your AI app manage Docker through Arcane. New here? Read the
[main README](../README.md) first, then [Get started](QUICKSTART.md).

| Page | What it helps you with |
|---|---|
| [Get started](QUICKSTART.md) | Get rarcane running, step by step |
| [Every tool](API.md) | How to call a tool, and what each one needs |
| [Settings](CONFIG.md) | Every setting and its default |
| [Sign-in with Google](AUTH.md) | Let people sign in instead of sharing a password |
| [The plugin](../plugins/rarcane/README.md) | Use rarcane as a plugin in Claude Code, Codex or Gemini |

For people who work on the code:

| Page | What it helps you with |
|---|---|
| [Where things are](ARCHITECTURE.md) | Which file holds what, and how to add an action |
| [Rules for the code](PATTERNS.md) | What `cargo xtask patterns` checks, and why |
| [Rust](RUST.md) | Set up your computer to build the code |
| [Tests](TESTING.md) | Run the tests, and try the tools against a real server |
| [Checks and releases](CI.md) | What GitHub runs, and how a release is made |
| [MCP registry](MCP-REGISTRY-PUBLISH-GUIDE.md) | How rarcane gets into the public list of MCP servers |
| [Plugin packages](PLUGINS.md) | What is in the plugin folder, and how to change it |
| [Tool contract](MCP_SCHEMA.md) | Made from the code: every group and its permission |
| [JSON contracts](contracts/README.md) | The plan that `scaffold_intent` returns |
| [Scripts](../scripts/README.md), [xtask](../xtask/README.md) | Small programs that help with the repo |

If a page and the code disagree, the code is right.

`sessions/`, `specs/` and `superpowers/` hold old notes and plans. `references/`, if you have
it, holds copies of other projects' docs, which `scripts/refresh-docs.sh` downloads. Don't
use either as instructions.
