---
title: "Rarcane settings"
created: "2026-07-30"
updated: "2027-01-02"
---

# Rarcane settings

rarcane looks in these places. What comes later wins:

1. The defaults below.
2. `~/.rarcane/config.toml`. Without that file, `config.toml` in the folder you start
   rarcane from.
3. `~/.rarcane/.env`, or `/data/.env` in a container.
4. Environment variables.

rarcane won't start if the `.env` file is a symlink. In a container, use environment
variables or the `.env` file: it doesn't look for `/data/config.toml`.

Keep keys and passwords in the `.env` file, and the rest in either.

## Arcane

| Environment variable | In `config.toml` under `[rarcane]` | Default |
|---|---|---|
| `RARCANE_API_URL` | `api_url` | empty: set the address of your Arcane. `/api` is added if it isn't there |
| `RARCANE_API_KEY` | `api_key` | empty: set your API key, and keep it secret |
| `RARCANE_LEGACY_API` | `legacy_api` | `false`. `true` for an Arcane older than version 3. 63 of the 144 tools don't work then |
| `RARCANE_MCP_ALLOW_DESTRUCTIVE` | none | `false`. `true` lets tools stop and delete things without `confirm` |

## The server

| Environment variable | In `config.toml` under `[mcp]` | Default |
|---|---|---|
| `RARCANE_MCP_HOST` | `host` | `127.0.0.1`, this computer only. `0.0.0.0` is every network |
| `RARCANE_MCP_PORT` | `port` | `40110` |
| `RARCANE_MCP_SERVER_NAME` | `server_name` | `arcane-rmcp` |
| `RARCANE_MCP_TOKEN` | `api_token` | empty. Apps with this password can look, but not change anything |
| `RARCANE_MCP_ALLOWED_HOSTS` | `allowed_hosts` | empty. Names or addresses other computers use to reach rarcane. It refuses others |
| `RARCANE_MCP_ALLOWED_ORIGINS` | `allowed_origins` | empty. More websites that may call rarcane |
| `RARCANE_MCP_NO_AUTH` | `no_auth` | `false`. Turns the password check off. On a network it also needs `RARCANE_NOAUTH` |
| `RARCANE_NOAUTH` | `trusted_gateway` | `false`. `true` lets everyone in if there is no password or sign-in |
| `RARCANE_HOME` | none | `~/.rarcane`. Another settings folder, only for `rarcane setup` |
| `RARCANE_DOCTOR_ACCEPT_INVALID_CERTS` | none | `false`. `true` lets `rarcane doctor`, and nothing else, accept a homemade certificate |
| `RUST_LOG` | none | `info` for the server, `warn` otherwise |
| `NO_COLOR` | none | empty. `1` turns colors in the log off |

Separate several hosts or websites with commas. On a network, rarcane only starts with a
password, with sign-in, or with `RARCANE_NOAUTH=true`.
[Who can use it](../README.md#who-can-use-it) explains who gets in with which settings.

The log goes to the terminal, the systemd journal or `docker logs`. rarcane writes no log
file.

## Sign-in with Google

| Environment variable | In `config.toml` under `[mcp.auth]` | Default |
|---|---|---|
| `RARCANE_MCP_AUTH_MODE` | `mode` | `bearer`. `oauth` turns on sign-in |
| `RARCANE_MCP_PUBLIC_URL` | `public_url` | empty |
| `RARCANE_MCP_GOOGLE_CLIENT_ID` | `google_client_id` | empty |
| `RARCANE_MCP_GOOGLE_CLIENT_SECRET` | `google_client_secret` | empty |
| `RARCANE_MCP_AUTH_ADMIN_EMAIL` | `admin_email` | empty |
| `RARCANE_MCP_TOKEN_ENCRYPTION_KEY` | none | empty. Sign-in doesn't start without it |
| `RARCANE_MCP_AUTH_SQLITE_PATH` | `sqlite_path` | `auth.db` in the settings folder |
| `RARCANE_MCP_AUTH_KEY_PATH` | `key_path` | `auth-jwt.pem` in the settings folder |
| none | `disable_static_token_with_oauth` | `false`: `RARCANE_MCP_TOKEN` keeps working next to sign-in |

Versions up to 0.5.0 keep sign-ins in `~/.labby`. Files that are already there stay in use,
until you set both paths.

`config.toml` also has `access_token_ttl_secs`, `refresh_token_ttl_secs`,
`auth_code_ttl_secs`, `register_rpm`, `authorize_rpm` and `allowed_client_redirect_uris`. It
accepts `allowed_emails` too, but that does nothing. [Sign-in with Google](AUTH.md) explains the rest.

## Docker

`docker-compose.prod.yml` reads these from `.env`, besides the settings above:

| Setting | Default | What it is |
|---|---|---|
| `RARCANE_MCP_BIND_ADDRESS` | `127.0.0.1` | The address where the container opens its port. The default is this computer only |
| `RARCANE_MCP_HOST_PORT` | `40110` | The port on your computer |
| `DOCKER_NETWORK` | `mcp` | The Docker network it joins. You create it yourself |

It always listens on port `40110` inside the container. It uses the image
`ghcr.io/dinglebear-ai/rarcane:latest`, and the user and group 1000. To change those, edit
the file.

## npm package

You only need these to test the package itself.

| Environment variable | What it does |
|---|---|
| `ARCANE_RMCP_SKIP_DOWNLOAD=1` | Skips the download during install |
| `ARCANE_RMCP_VERSION` or `ARCANE_RMCP_BINARY_VERSION` | Picks the release to download |
| `ARCANE_RMCP_REPO` | Downloads from another GitHub repo |
| `ARCANE_RMCP_RELEASE_BASE_URL` | Downloads from another address |
| `ARCANE_RMCP_ALLOW_INSECURE_HTTP=1` | Allows a download address without `https` |
