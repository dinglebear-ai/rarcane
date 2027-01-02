---
title: "Plugin packages"
created: "2026-07-30"
updated: "2027-01-02"
---

# Plugin packages

`plugins/rarcane/` is one plugin for three apps. This page is for people who change it. To
use it, read [the plugin's README](../plugins/rarcane/README.md).

## Files

| File | What it is for |
|---|---|
| `.claude-plugin/plugin.json` | Claude Code: name, skills and the settings it asks for |
| `.mcp.json` | Claude Code: starts `rarcane mcp` and passes the settings on |
| `.codex-plugin/plugin.json` | Codex: name, skills, and the texts and icon in its list |
| `mcp.codex.json` | Codex: starts `rarcane mcp` without settings |
| `gemini-extension.json` | Gemini: name, settings, and the address of a running server |
| `skills/rarcane/SKILL.md` | Tells the AI how to use the tools. All three apps share it |
| `monitors/monitors.json`, `scripts/watch.sh` | Claude Code: says when the server goes down or comes back |
| `scripts/plugin-setup.sh` | Runs `rarcane setup plugin-hook`. Nothing calls it by itself |
| `assets/icon.png` | The icon |

The plugin doesn't contain rarcane. People install that first. `just build-plugin` puts a
copy in `plugins/rarcane/bin/`, for trying things out.

## How settings arrive

- **Claude Code** asks for the settings in `userConfig`. The `env` block of `.mcp.json` turns
  them into `RARCANE_*` variables, such as `rarcane_api_url` into `RARCANE_API_URL`.
- **Codex** passes nothing on. rarcane reads its own variables and `~/.rarcane/.env`.
- **Gemini** connects to `<server_url>/mcp` with `api_token` as the password. It doesn't
  start rarcane, so the keys for Arcane belong on the server.

When you add a setting in `userConfig`, add it to the `env` block of `.mcp.json` and to
`apply_plugin_options()` in `src/cli/setup.rs`. Mark keys and passwords with
`"sensitive": true`.

## Rules

- No `version` in any of the three plugin files. The marketplace uses the commit, and a
  version would list the plugin twice.
- No hooks: no `hooks/` folder and no `hooks` field. Nothing may run by itself when a session
  starts.
- The texts must say that rarcane can change things. It can.
- There is one skill for all apps. Change it together with the tools.
- A change in `plugins/rarcane/` also needs a change on this page, or a check fails.

## Setup

People run setup themselves:

```bash
rarcane setup check     # only looks
rarcane setup repair    # makes the folder and the settings file
```

Other programs can use the command that all Dinglebear servers have:

```bash
<binary> setup plugin-hook
<binary> setup plugin-hook --no-repair
```

It copies rarcane to `~/.local/bin`, looks, and repairs only what stops rarcane from working. With `--no-repair` it
repairs nothing. It answers in JSON:

| Field | What it says |
|---|---|
| `exit_policy` | `success`, `advisory_failure` or `blocking_failure` |
| `blocking_failures` | What stops rarcane from working, such as a missing folder or key. The command fails |
| `advisory_failures` | What you should know, such as a port that is already in use. The command succeeds |
| `ran_repair`, `no_repair` | Whether it repaired something, and whether you told it not to |

Setup doesn't start Docker or systemd services.

## Check your change

```bash
just validate-plugin
cargo test --test plugin_contract
```

They check that the files can be read and agree with each other, that keys are marked as
secret, and that there are no versions and no hooks.
