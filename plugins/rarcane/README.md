# rarcane plugin

Lets Claude Code, Codex or Gemini manage Docker through Arcane. It holds the connection to
rarcane and a skill that tells the AI how to use it.

## Before you start

The plugin doesn't contain rarcane. [Install it](../../README.md#install-it) first, and check
that your terminal finds it:

```bash
rarcane --version
```

You also need the address of your Arcane and an API key from it.

## Claude Code

Turn the plugin on and fill in 2 settings:

| Setting | What to fill in |
|---|---|
| Arcane API URL | The address of your Arcane, such as `https://arcane.example.com` |
| Arcane API key | The key you made in Arcane |

Claude Code then starts rarcane by itself and passes these on. The other settings are for a
server that runs by itself, so leave them as they are.

## Codex

Codex starts rarcane by itself too, but asks for no settings. Put them in
`~/.rarcane/.env`:

```bash
RARCANE_API_URL=https://arcane.example.com
RARCANE_API_KEY=your-arcane-api-key
```

## Gemini

Gemini connects to a server that is already running. Start one with `rarcane serve`, and fill
in:

| Setting | What to fill in |
|---|---|
| `server_url` | The address of the server, without `/mcp`. Normally `http://localhost:40110` |
| `api_token` | The password of the server (`RARCANE_MCP_TOKEN`), if it has one |

## Check that it works

Ask "Is rarcane set up?", or run:

```bash
rarcane setup check
rarcane doctor
```

`rarcane setup repair` makes the folder and a settings file if they are missing. Nothing runs
by itself when a session starts.

## Messages about the server

In Claude Code 2.1.105 or newer, the plugin looks every 15 seconds whether a server answers
on `http://localhost:40110`. Claude gets a message only when something changes:

| Message | What it means |
|---|---|
| `UP` | The server answers |
| `DOWN` | Nothing answers. This is normal if you don't run `rarcane serve` |
| `DEGRADED(HTTP N)` | The server answers with an error |

This is only about a server that runs by itself. The one that Claude Code starts works
without it.
