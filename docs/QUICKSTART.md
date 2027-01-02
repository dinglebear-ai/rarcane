---
title: "Get started with rarcane"
created: "2026-07-30"
updated: "2027-01-02"
---

# Get started with rarcane

You need a running Arcane and Node.js.

This page is about version 0.5.0. Until it is out, `npx` gives you 0.4.4, which has fewer tools.
[The README](../README.md#install-it) says how to get 0.5.0 today.

## 1. Tell rarcane where Arcane is

Create an API key in Arcane's settings. Whoever has it can do what you can do in Arcane.

Put it in `~/.rarcane/.env`. That keeps it out of your command history:

```bash
mkdir -p ~/.rarcane
chmod 700 ~/.rarcane
touch ~/.rarcane/.env
chmod 600 ~/.rarcane/.env
```

Open that file in an editor and add:

```bash
RARCANE_API_URL=https://arcane.example.com
RARCANE_API_KEY=...
```

If your Arcane is older than version 3, also add `RARCANE_LEGACY_API=true`.

## 2. Check that it works

```bash
npx -y @dinglebear/rarcane call --action environment --subaction list
```

This lists the computers that Arcane manages. Use an `id` from it to see the containers
there:

```bash
npx -y @dinglebear/rarcane call --action container --subaction list --env-id <id>
```

Both only read. A change that stops or deletes something also needs `--confirm`:

```bash
npx -y @dinglebear/rarcane call --action container --subaction stop --env-id <id> --id my-container --confirm
```

## 3. Connect your AI app

**On the same computer.** In Claude Code:

```bash
claude mcp add rarcane -- npx -y @dinglebear/rarcane mcp
```

In Codex:

```bash
codex mcp add rarcane -- npx -y @dinglebear/rarcane mcp
```

**Over the network.** Start rarcane. Without more settings it only answers this computer:

```bash
npx -y @dinglebear/rarcane serve
```

In another window, check that it runs, then connect your app to
`http://127.0.0.1:40110/mcp`:

```bash
curl -sf http://127.0.0.1:40110/health
```

This way, any program on your computer gets in without a password. Never put a proxy in
front of it. To let other computers in, read
[Who can use it](../README.md#who-can-use-it) first.

To run it in a container, see [Run it with Docker](../README.md#run-it-with-docker). For
the plugin, see [its README](../plugins/rarcane/README.md).

## Start it with your computer, on Linux

systemd can keep rarcane running. This needs `rarcane` in `~/.local/bin`, where the install
script puts it, and your settings in `~/.rarcane/.env`. Save this as
`~/.config/systemd/user/rarcane-mcp.service`:

```ini
[Unit]
Description=rarcane MCP server
After=network.target

[Service]
Type=simple
ExecStart=%h/.local/bin/rarcane serve
Restart=on-failure
RestartSec=5

[Install]
WantedBy=default.target
```

Then start it, and read its log:

```bash
systemctl --user daemon-reload
systemctl --user enable --now rarcane-mcp.service
journalctl --user -u rarcane-mcp.service -f
```

After an update, restart it with `systemctl --user restart rarcane-mcp.service`. To keep it
running while you are signed out, run `loginctl enable-linger` once.

## When something is wrong

`rarcane doctor` checks your settings and whether Arcane answers. The README lists
[the messages you may see](../README.md#when-something-goes-wrong).
