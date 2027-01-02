---
title: "Sign-in with Google"
created: "2026-07-30"
updated: "2027-01-02"
---

# Sign-in with Google

With this, people sign in to rarcane with their Google account instead of sharing one
password. They can also get permission to change things, which the password never gives. If
only you use rarcane, on one computer, you don't need it: use `rarcane mcp`.

## Set it up

1. Give rarcane an `https://` address through a reverse proxy, such as
   `https://rarcane.example.com`.
2. Create an OAuth client at Google, of the type "Web application". Register exactly the
   return address that rarcane uses: your address followed by `/auth/google/callback`.
3. Set these as environment variables or in `~/.rarcane/.env`. In `config.toml` they don't
   work at the moment:

   ```bash
   RARCANE_MCP_HOST=0.0.0.0
   RARCANE_MCP_AUTH_MODE=oauth
   RARCANE_MCP_PUBLIC_URL=https://rarcane.example.com
   RARCANE_MCP_GOOGLE_CLIENT_ID=...
   RARCANE_MCP_GOOGLE_CLIENT_SECRET=...
   RARCANE_MCP_AUTH_ADMIN_EMAIL=admin@example.com
   RARCANE_MCP_TOKEN_ENCRYPTION_KEY=...
   ```

   Make the last one with `openssl rand -hex 32`. Store it with your secrets and don't
   change it later.
4. Choose where sign-ins are kept. The default is the folder `~/.labby`, which other
   Dinglebear servers use too. Give rarcane its own files:

   ```bash
   RARCANE_MCP_AUTH_SQLITE_PATH=/home/you/.rarcane/auth.db
   RARCANE_MCP_AUTH_KEY_PATH=/home/you/.rarcane/auth-jwt.pem
   ```

   In a container, use `/data/auth.db` and `/data/auth-jwt.pem`. Keep both files when you
   update, or everyone has to sign in again.
5. Start `rarcane serve` and connect a test app before you rely on it.

With `RARCANE_MCP_HOST=127.0.0.1` there is no sign-in, and everyone who reaches rarcane gets
in. So keep `0.0.0.0` when a proxy stands in front of it, and use a firewall or a Docker
network to make sure that people only come in through the proxy.

## Who gets in

- The Google account in `RARCANE_MCP_AUTH_ADMIN_EMAIL` may sign in.
- `RARCANE_MCP_TOKEN` keeps working next to sign-in. To stop that, leave it empty, or set
  `disable_static_token_with_oauth = true` under `[mcp.auth]` in `config.toml`.
- Looking needs the permission `rarcane:read`. The tools that change something need
  `rarcane:write`, which your app asks for when you sign in.

## Only one copy

Run one rarcane at an address when you use sign-in. The list of sign-ins and the key that
signs them are files on that computer. Two copies would not know each other's sign-ins.

## Addresses

Apps find the sign-in pages by themselves. rarcane describes them at the standard addresses,
and also under `/mcp`:

```text
/mcp/.well-known/oauth-authorization-server
/mcp/.well-known/openid-configuration
/mcp/.well-known/oauth-protected-resource
```

The address your app connects to is your public address followed by `/mcp`.

The sign-in itself comes from the `labby-auth` library, at a fixed version. It has more
settings. They all start with `RARCANE_MCP_` too.
