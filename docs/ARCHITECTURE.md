---
title: "Where things are"
created: "2026-07-30"
updated: "2027-01-02"
---

# Where things are

rarcane has one job: pass what an app or the command line asks on to Arcane. Arcane already
has a web page and a web API, so rarcane adds neither.

## Layers

```text
ArcaneClient  (src/arcane.rs)     calls to Arcane, and reading its answers
      |
ArcaneService (src/app.rs)        checks, addresses, input, and the shape of the answer
      |
      +-- MCP (src/mcp/)          the MCP standard, and who may do what
      +-- CLI (src/cli.rs)        reads the command line, prints JSON
```

All decisions belong in `ArcaneService`. MCP and the command line only read their input,
call it and pass the answer on. That way both always behave the same.

## Files

| File | What it does |
|---|---|
| `src/actions.rs` | The list of everything rarcane can do: address, permission, what it needs, and whether it needs a yes |
| `src/arcane.rs` | The web client for Arcane. An answer may be up to 8 MiB, and 16 calls run at once |
| `src/app.rs` | The checks and the calls. Also turns the older addresses into those of Arcane 3 |
| `src/mcp/tools.rs` | Passes a tool call to the service |
| `src/mcp/schemas.rs` | Makes the description of each tool from `src/actions.rs` |
| `src/mcp/rmcp_server.rs` | Tools, the resource, the prompt, and the permission check |
| `src/mcp/transport.rs` | The HTTP connection, and which host names and websites it accepts |
| `src/mcp/prompts.rs` | The prompt `quick_start` |
| `src/server.rs` | Decides who gets in |
| `src/server/routes.rs` | The addresses `/mcp`, `/health` and `/status`, and those for sign-in |
| `src/cli.rs` | The command line |
| `src/cli/doctor.rs`, `setup.rs`, `watch.rs` | `rarcane doctor`, `setup` and `watch` |
| `src/config.rs` | Reads the settings |
| `src/token_limit.rs` | Cuts answers to apps at 40,000 bytes |
| `src/main.rs` | Picks between the server, stdio and the command line |
| `xtask/` | Small programs for the repo. See [its README](../xtask/README.md) |

## Who gets in

`AuthPolicy` in `src/server.rs` has these values:

| Value | When | Password | Permissions |
|---|---|---|---|
| `LoopbackDev` | rarcane only listens on this computer, or runs with `rarcane mcp` | Not checked | Not checked |
| `TrustedGatewayUnscoped` | On a network, with `RARCANE_NOAUTH=true` and either `RARCANE_MCP_NO_AUTH=true` or no password and no sign-in | Not checked | Not checked |
| `Mounted { auth_state: None }` | On a network, with a password | Checked | Checked. The password gives only `rarcane:read` |
| `Mounted { auth_state: Some(_) }` | On a network, with sign-in | Checked | Checked |

In every other case on a network, rarcane doesn't start. An action that isn't in the list
is always refused.

## Errors

- Input that isn't right gives an error that says what is missing and how to fix it.
- When Arcane refuses or can't be reached, the app gets the status and a fixed text. What
  Arcane wrote stays out, because it could hold secrets.
- Unexpected errors give the app a general message. The details are in rarcane's log.
- rarcane never repeats a change by itself. It may have been done already.

## Add an action

Most actions are one entry in a table:

1. Add it to `ACTION_SPECS` in `src/actions.rs`: group, action, method, address, permission,
   whether it needs an environment or an `id`, and whether it needs a yes. Mark everything
   that stops, deletes or overwrites something as `destructive`.
2. If the address differs in Arcane 3, add it to `route` in `src/app.rs`, and to
   `tests/arcane-3.6-routes.txt`.
3. If it takes input that no other action takes, add that to `src/mcp/schemas.rs`.
4. Write a test that checks the answer, not only that there was one.
5. Name it in the README and in `plugins/rarcane/skills/rarcane/SKILL.md`. Then run
   `python3 scripts/check-schema-docs.py --write`.
6. Update [Every tool](API.md) and the counts in the README.

The help, the tool descriptions and the command line follow from the table.
