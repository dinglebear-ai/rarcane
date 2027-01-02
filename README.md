![Rarcane](https://raw.githubusercontent.com/dinglebear-ai/rarcane/main/assets/brand/banner.png)

# rarcane

Lets your AI app manage your Docker containers and Compose projects through Arcane.

Ask your assistant "which containers are stopped?", "is there an update for my images?" or
"restart Jellyfin". It does that through [Arcane](https://github.com/getarcaneapp/arcane), a
web app for managing Docker. You can do the same things by hand with the `rarcane` command.

rarcane is an MCP server: a program that gives an AI app new tools. MCP is the standard
that apps such as Claude and Codex use to talk to them.

**It can change your containers.** 50 of its 144 tools change something. The 28 that stop,
restart or delete things need a clear yes in each call. The other 22, such as starting a
container or pulling an image, work at once. Read [Keep it safe](#keep-it-safe) first.

You need a running Arcane and an API key for it. rarcane does not replace Arcane and never
talks to Docker itself.

## Contents

- [Install it](#install-it)
- [Try it](#try-it)
- [Connect it to your AI app](#connect-it-to-your-ai-app)
- [What it can do](#what-it-can-do)
- [Use the command line](#use-the-command-line)
- [Settings](#settings)
- [Who can use it](#who-can-use-it)
- [Keep it safe](#keep-it-safe)
- [Run it with Docker](#run-it-with-docker)
- [When something goes wrong](#when-something-goes-wrong)
- [How it works](#how-it-works)
- [Work on the code](#work-on-the-code)
- [Names](#names)
- [Related servers](#related-servers)
- [More docs](#more-docs)
- [License](#license)

## Install it

Pick one way. If you have Node.js, `npx` is the quickest: it downloads rarcane and runs it.

| Way | Command | Good for |
|---|---|---|
| npx | `npx -y @dinglebear/rarcane --help` | Trying it out, and AI apps on your own computer |
| Install script | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/rarcane/main/scripts/install.sh \| bash` | A computer without Node.js |
| Docker | See [Run it with Docker](#run-it-with-docker) | One server that several apps share |
| From source | `cargo build --release` | Working on the code |
| Claude Code plugin | `claude --plugin-dir ./plugins/rarcane` | Trying the plugin from a copy of this repo. See [Use the plugin](#use-the-plugin) |

> **Version 0.5.0 isn't out yet.** This README describes it. For now, npx and the install
> script give you 0.4.4. That version has one tool, `arcane`, instead of 144, and doesn't run
> on Macs. To get everything below today, [build it from source](#build-it-from-source).

From 0.5.0 on, the ready-made downloads work on Linux (x64), Windows (x64) and Macs with Apple
Silicon.

The install script puts `rarcane` in `~/.local/bin`. Set `INSTALL_DIR` to use another
folder, and `ARCANE_RMCP_VERSION` to pick a release, such as `v0.4.4`. On Windows it needs
a Unix shell such as Git Bash. Both the script and npx compare the download with its
checksum.

### Build it from source

You need Rust 1.99.1 or newer.

```bash
git clone https://github.com/dinglebear-ai/rarcane
cd rarcane
cargo build --release
./target/release/rarcane --help
```

To use it from anywhere, run `./target/release/rarcane setup install`. It copies rarcane
into `~/.local/bin`.

## Try it

### 1. Create an API key

Open Arcane's settings and create an API key. Whoever has it can do what you can do in
Arcane, so keep it secret.

### 2. Tell rarcane where Arcane is

```bash
export RARCANE_API_URL=https://arcane.example.com
export RARCANE_API_KEY=...
```

rarcane adds `/api` to the address if it isn't there. If your Arcane is older than version
3, also set `RARCANE_LEGACY_API=true`.

### 3. Ask for your environments

```bash
npx -y @dinglebear/rarcane call --action environment --subaction list
```

An environment is one computer with Docker that Arcane manages. Use its `id` to see its
containers:

```bash
npx -y @dinglebear/rarcane call --action container --subaction list --env-id <id>
```

Both only read. `rarcane status` also answers, but it only says that rarcane works. It
doesn't ask Arcane.

## Connect it to your AI app

There are 2 ways to connect:

- **On the same computer (stdio).** The app starts rarcane itself and talks to it directly.
  This is the simplest way.
- **Over the network (HTTP).** You start rarcane once, and one or more apps connect to its
  address.

### Claude Code, on the same computer

```bash
claude mcp add rarcane \
  -e RARCANE_API_URL=https://arcane.example.com \
  -e RARCANE_API_KEY=... \
  -- npx -y @dinglebear/rarcane mcp
```

Or put it in a project's `.mcp.json`. Don't commit that file with a real key in it:

```json
{
  "mcpServers": {
    "rarcane": {
      "command": "npx",
      "args": ["-y", "@dinglebear/rarcane", "mcp"],
      "env": {
        "RARCANE_API_URL": "https://arcane.example.com",
        "RARCANE_API_KEY": "..."
      }
    }
  }
}
```

### Claude Code, over the network

Start rarcane first. It only answers apps on the same computer, and needs no password:

```bash
npx -y @dinglebear/rarcane serve
```

Check that it runs, then connect to it:

```bash
curl -sf http://127.0.0.1:40110/health
claude mcp add --transport http rarcane http://127.0.0.1:40110/mcp
```

If rarcane asks for a password, send it along:

```json
{
  "mcpServers": {
    "rarcane": {
      "type": "http",
      "url": "http://192.168.1.5:40110/mcp",
      "headers": {
        "Authorization": "Bearer ${RARCANE_MCP_TOKEN}"
      }
    }
  }
}
```

### Codex

```bash
codex mcp add rarcane -- npx -y @dinglebear/rarcane mcp
```

Or in Codex's `config.toml`:

```toml
[mcp_servers.rarcane]
command = "npx"
args = ["-y", "@dinglebear/rarcane", "mcp"]
```

Codex doesn't pass all your environment variables on. The simplest way is to put
`RARCANE_API_URL` and `RARCANE_API_KEY` in `~/.rarcane/.env`, which rarcane reads itself.

### Other apps

Most apps accept settings like these, with rarcane installed on your computer:

```json
{
  "command": "rarcane",
  "args": ["mcp"],
  "env": {
    "RARCANE_API_URL": "https://arcane.example.com",
    "RARCANE_API_KEY": "..."
  }
}
```

To share one rarcane between several apps, you can also add it to
[Labby](https://github.com/dinglebear-ai/labby) as an HTTP server.

### Use the plugin

The plugin adds the tools, a skill that teaches your assistant to use them well, and a
watcher that tells it when a rarcane server goes down. It needs `rarcane` on your `PATH`.

From a copy of this repo, `claude --plugin-dir ./plugins/rarcane` starts Claude Code with
it. Use the plugin or add the server by hand, not both, or you get every tool twice. The
[plugin's README](plugins/rarcane/README.md) has more.

### Without an app

You can call a tool by hand to see what it returns:

```bash
curl -s -X POST http://127.0.0.1:40110/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"arcane_environment_list","arguments":{}}}'
```

## What it can do

There is one tool for each thing, 144 in all. A tool's name is `arcane_`, the group and the
action, with `_` for each `-`: `arcane_container_list`, `arcane_image_update_check_all`.

An action in **bold** stops, restarts, deletes or replaces something, and needs a clear yes.

| Group | You can see | You can change |
|---|---|---|
| `environment` | `list`, `get`, `test`, `version` | `create`, `update`, **`delete`**, **`sync`** |
| `project` | `list`, `get`, `counts`, `tags`, `references`, `revisions`, `runtime`, `updates`, `list-backups`, `backup-options`, `backup-policies` | `create`, `update`, `up`, `pull`, `build`, **`down`**, **`restart`**, **`destroy`**, **`redeploy`**, **`archive`**, **`unarchive`** |
| `container` | `list`, `get`, `stats`, `processes` | `create`, `start`, `update`, **`stop`**, **`restart`**, **`delete`**, **`pause`**, **`unpause`** |
| `image` | `list`, `get`, `counts`, `builds`, `build-status`, `history` | `pull`, `scan`, **`delete`**, **`prune`** |
| `network` | `list`, `get`, `counts`, `topology` | `create`, **`delete`**, **`prune`** |
| `volume` | `list`, `get`, `browse`, `list-backups`, `counts`, `sizes`, `usage`, `backup-policy` | `create`, `create-backup`, **`delete`**, **`prune`**, **`delete-backup`**, **`restore`**, **`restore-files`** |
| `system` | `docker-info`, `convert`, `health`, `ready`, `disk-usage`, `temperatures`, `ports`, `upgrade-check`, `upgrade-job` | `start-all`, **`stop-all`**, **`start-stopped`**, **`prune`** |
| `image-update` | `check-all`, `check`, `check-batch`, `summary`, `refs`, `release-notes` | |
| `vulnerability` | `summary`, `list`, `scanner-status`, `list-ignored` | `ignore`, `unignore` |
| `registry` | `list`, `get`, `test`, `usage`, `repositories`, `tags-list` | `create`, `update`, **`delete`** |
| `gitops` | `list`, `get`, `status`, `browse`, `backup-history` | `create`, `update`, **`delete`**, **`sync`** |
| `job` | `list`, `schedules`, `runs` | |
| `activity` | `list`, `get` | |
| `event` | `list`, `stats` | |
| `backup` | `history`, `stats` | |
| `updater` | `status`, `overview`, `history` | |
| `swarm` | `status`, `nodes`, `node`, `node-tasks`, `services`, `service-tasks`, `stacks`, `stack`, `stack-tasks`, `stack-services`, `tasks` | |

`system convert` turns a `docker run` command into a Compose file. It changes nothing.

There are 4 more tools: `arcane_help` lists everything above, `arcane_status` says that
rarcane works, and `arcane_elicit_name` and `arcane_scaffold_intent` are examples for people
who build servers like this one. They are called `elicit_name` and `scaffold_intent` in the
list that `arcane_help` gives, and you can ignore them.

### What a tool needs

Most tools need `envId`, the environment. Tools for one thing also need its `id`. Anything
else goes in `params`:

```json
{"name":"arcane_container_list","arguments":{"envId":"<id>","params":{"status":"running","limit":10}}}
```

Each tool tells your app what it accepts. [Every tool](docs/API.md) lists what each one
needs, and which ones need Arcane 3.

### Say yes to a change

An action in bold does nothing until the call says `confirm`:

```json
{"name":"arcane_container_stop","arguments":{"envId":"<id>","id":"my-container","params":{"confirm":true}}}
```

Your app fills that in, so check what it is about to do before you approve the call.

With a password, apps can only look. See [Who can use it](#who-can-use-it).

### What it leaves out

rarcane has a fixed list of actions. It can't add a computer to Arcane, open a shell in a
container, show or store passwords of registries and Git, or move files. Do those in
Arcane. It has no web page either, because Arcane is one.

### Also there

rarcane offers a ready-made prompt, `quick_start`, that makes your assistant check that
rarcane works and look at what it can do. Apps can read the description of every tool at
`rarcane://schema/mcp-tool`.

The older tool `arcane` takes an `action` and a `subaction`. It still works for apps that
were set up with it, but it is no longer listed. Use the separate tools for anything new.

## Use the command line

```bash
rarcane call --action container --subaction list --env-id <id>
rarcane call --action container --subaction list --env-id <id> --params-json '{"status":"running","limit":10}'
rarcane call --action system --subaction docker-info --env-id <id>
rarcane call --action container --subaction stop --env-id <id> --id my-container --confirm

rarcane help                            # everything `call` can do
rarcane help --domain container         # only one group
rarcane status                          # says that rarcane works, without asking Arcane

rarcane serve                           # start the server on port 40110
rarcane mcp                             # for an app that starts rarcane itself (stdio)
rarcane watch [--url URL] [--interval 10]   # say when a rarcane server goes up or down
rarcane doctor [--json]                 # check your settings and the connection
rarcane setup check                     # look only: is everything in place?
rarcane setup repair                    # create the settings folder and file
rarcane setup install                   # copy rarcane into ~/.local/bin
rarcane setup plugin-hook [--no-repair]
```

The actions are those in [the table above](#what-it-can-do). The answers are JSON.
`rarcane` without a command starts the server too. Don't put passwords in `--params-json`.

`setup repair` writes `~/.rarcane/.env` from scratch. It keeps the address and key of
Arcane, where rarcane listens, the password and the sign-in settings. It drops every other
line, such as `RARCANE_LEGACY_API` and `RARCANE_MCP_ALLOWED_HOSTS`, so copy the file first
if you changed it.

`setup plugin-hook` is left from an older plugin. It copies rarcane into `~/.local/bin`,
runs the check, and repairs if that is needed. With `--no-repair` it copies and only looks.

## Settings

rarcane reads its settings from environment variables. To keep them in a file, put them in
`~/.rarcane/.env`, or `/data/.env` in a container, one `NAME=value` per line. A variable
that is already set wins over that file.

Settings can also go in `~/.rarcane/config.toml`, or a `config.toml` in the folder you start
rarcane from. Environment variables and the `.env` file win over it. See
[`config.example.toml`](config.example.toml) and [the settings page](docs/CONFIG.md).

### Arcane

| Setting | Default | What it is |
|---|---|---|
| `RARCANE_API_URL` | empty | The address of your Arcane, such as `https://arcane.example.com` |
| `RARCANE_API_KEY` | empty | The API key from step 1 |
| `RARCANE_LEGACY_API` | `false` | `true` if your Arcane is older than version 3 |
| `RARCANE_MCP_ALLOW_DESTRUCTIVE` | `false` | `true` lets tools stop and delete things without `confirm`. Leave it off |

### The server

These matter when you run `rarcane serve`.

| Setting | Default | What it is |
|---|---|---|
| `RARCANE_MCP_HOST` | `127.0.0.1` | Where it listens. `127.0.0.1` is only this computer, `0.0.0.0` is every network |
| `RARCANE_MCP_PORT` | `40110` | The port it listens on |
| `RARCANE_MCP_TOKEN` | empty | The password apps must send to use rarcane. It only lets them look |
| `RARCANE_MCP_NO_AUTH` | `false` | `true` turns the password check off. On a network it also needs `RARCANE_NOAUTH=true` |
| `RARCANE_NOAUTH` | `false` | `true` lets everyone in if there is no password or sign-in. See [Who can use it](#who-can-use-it) |
| `RARCANE_MCP_ALLOWED_HOSTS` | empty | The names or addresses other computers use to reach rarcane, separated by commas, such as `192.168.1.5,myserver`. Without it only `localhost` and the public address work |
| `RARCANE_MCP_ALLOWED_ORIGINS` | empty | Extra websites that may call rarcane from a browser, separated by commas |
| `RARCANE_MCP_SERVER_NAME` | `arcane-rmcp` | The name it gives at `/status` and in its log |
| `RARCANE_HOME` | `~/.rarcane` | Another settings folder. Only `rarcane setup` reads it |
| `RUST_LOG` | `info` for the server, `warn` otherwise | How much rarcane writes to its log |

### Sign-in with Google

These matter when you set `RARCANE_MCP_AUTH_MODE=oauth`. The [sign-in page](docs/AUTH.md)
has the steps and more settings.

| Setting | Default | What it is |
|---|---|---|
| `RARCANE_MCP_AUTH_MODE` | `bearer` | `oauth` turns on sign-in with Google |
| `RARCANE_MCP_PUBLIC_URL` | empty | The address people use to reach rarcane |
| `RARCANE_MCP_GOOGLE_CLIENT_ID` | empty | The client ID from Google |
| `RARCANE_MCP_GOOGLE_CLIENT_SECRET` | empty | The client secret from Google |
| `RARCANE_MCP_TOKEN_ENCRYPTION_KEY` | empty | Required. 64 hex digits: create them with `openssl rand -hex 32`, store them with your secrets and don't change them |
| `RARCANE_MCP_AUTH_ADMIN_EMAIL` | empty | The Google account that may sign in |
| `RARCANE_MCP_AUTH_SQLITE_PATH` | `~/.labby/auth.db` | Where sign-ins are stored |
| `RARCANE_MCP_AUTH_KEY_PATH` | `~/.labby/auth-jwt.pem` | The key that signs them |

### npm package

You only need these to test the package itself. The install script reads the last three too.

| Setting | What it does |
|---|---|
| `ARCANE_RMCP_SKIP_DOWNLOAD=1` | Skips the download during install |
| `ARCANE_RMCP_VERSION` or `ARCANE_RMCP_BINARY_VERSION` | Picks the release to download. The script only knows the first |
| `ARCANE_RMCP_REPO` | Downloads from another GitHub repo |
| `ARCANE_RMCP_RELEASE_BASE_URL` | Downloads from another address |

## Who can use it

Anyone who can reach rarcane can see your containers, and may be able to change them. Decide
who that is:

| How you run it | Who gets in | What they can do |
|---|---|---|
| `rarcane mcp` | The app that started it. It runs as you | Everything |
| `RARCANE_MCP_HOST=127.0.0.1`, the default | Any program on this computer, without a password. This is so even if you set `RARCANE_MCP_TOKEN` | Everything |
| `RARCANE_MCP_TOKEN` is set | Apps that send the header `Authorization: Bearer <token>` | Only look |
| `RARCANE_MCP_AUTH_MODE=oauth` | People who sign in with an allowed Google account. `RARCANE_MCP_TOKEN` keeps working next to it | What the app asked for at sign-in |
| `RARCANE_NOAUTH=true`, without a password or sign-in | Everyone who can reach it. Only do this behind a proxy that asks for a password itself | Everything |

There are 2 permissions. `rarcane:read` is enough to look. The 50 tools that change
something need `rarcane:write`, which also allows looking. The password only gives
`rarcane:read`, so a change is refused with `requires scope: rarcane:write`. To change
things over a network, use sign-in, or a proxy that checks who gets in.

On a network, rarcane won't start without a password, sign-in or `RARCANE_NOAUTH=true`.

`/health` and `/status` never need a password. They show that rarcane runs and its version,
and nothing about your containers.

## Keep it safe

- Check what your app is about to do before you approve it. Deleting a volume or a project
  can lose data for good.
- The 22 changes without a second question include creating, starting and updating
  containers, and `system start-all`, which starts everything in an environment.
- Leave `RARCANE_MCP_ALLOW_DESTRUCTIVE` off. It removes the question before every stop and
  delete.
- Keep API keys and passwords in environment variables, the `.env` file or your AI app's
  secret storage. Never pass them as input to a tool.
- Arcane decides what the API key may do. rarcane can't make a key safer than it is.
- Before you open rarcane to other computers, put a reverse proxy with TLS (an `https://`
  address) in front of it. Never put a proxy in front of a rarcane that listens on
  `127.0.0.1`: everyone who reaches the proxy gets in without a password.
- After a failed change, look in Arcane before you try again. rarcane doesn't repeat it by
  itself, because part of it may have been done.

## Run it with Docker

You need the files of this repo and Docker.

1. Copy `.env.example` to `.env`. Set `RARCANE_API_URL`, `RARCANE_API_KEY` and a long random
   `RARCANE_MCP_TOKEN`: `openssl rand -hex 32` makes one. Inside the container, `localhost`
   is the container. For an Arcane on the same computer, use
   `http://host.docker.internal:<port>`.
2. Say where the container should listen. The two addresses under `ports` in
   `docker-compose.prod.yml` are from another setup, and Docker can't start with them on
   your computer. Put your own there. For this computer only, use this one line:

   ```yaml
   ports:
     - "127.0.0.1:40110:40110/tcp"
   ```

   To let other computers in, use this computer's own address instead of `127.0.0.1`. Also
   add that address to `RARCANE_MCP_ALLOWED_HOSTS` in `.env`, such as `192.168.1.5`, or
   rarcane refuses them.
3. Create the Docker network once, and the folder for its data. The container runs as user
   and group 1000, so they must be able to write to it.

   ```bash
   docker network create mcp
   install -d -m 700 "$HOME/.rarcane"
   ```

4. Build the image. The one on GitHub can't be downloaded without signing in yet.

   ```bash
   docker build -f config/Dockerfile -t ghcr.io/dinglebear-ai/rarcane:latest .
   ```

5. Start it, and check it at the address you chose:

   ```bash
   docker compose -f docker-compose.prod.yml up -d
   curl -sf http://127.0.0.1:40110/health
   ```

Always name `docker-compose.prod.yml`. The file `docker-compose.yml` doesn't work at the
moment, so a plain `docker compose up` and the `just docker-*` commands fail.

With a password, apps can only look at your containers.
[Who can use it](#who-can-use-it) says how to allow changes.

For sign-in with Google in a container, also set `RARCANE_MCP_AUTH_SQLITE_PATH=/data/auth.db`
and `RARCANE_MCP_AUTH_KEY_PATH=/data/auth-jwt.pem`. The container can't write anywhere else.
To use another Docker network than `mcp`, set `DOCKER_NETWORK`.

## When something goes wrong

Start with `rarcane doctor`. It checks your settings and the connection. You can ignore
"Binary in PATH" if you use `npx`. "Upstream reachable" means Arcane: it only says whether
something answers at that address, not whether your key is right.

`rarcane setup check` always asks for `RARCANE_MCP_TOKEN`. You don't need one on your own
computer.

| What you see | Why | What to do |
|---|---|---|
| `RARCANE_API_URL is not set` or `RARCANE_API_KEY is not set` | rarcane doesn't know your Arcane | Set it as an environment variable or in `~/.rarcane/.env` |
| `Arcane API error 401` | Arcane refuses the key | Create a new one in Arcane |
| `Arcane API error 404` on everything | Your Arcane may be older than version 3 | Set `RARCANE_LEGACY_API=true` |
| `requires Arcane 3` | The action is newer than your Arcane | Update Arcane, or do without it |
| `confirmation required` | The call didn't say yes to a change | Check what will change, then add `confirm` |
| `requires scope: rarcane:write` | The password only lets apps look | See [Who can use it](#who-can-use-it) |
| `Refusing to bind MCP server...` | rarcane won't open to a network without a password | Set `RARCANE_MCP_TOKEN`, or `RARCANE_MCP_HOST=127.0.0.1` for this computer only |
| `missing bearer token` or `invalid bearer token` from `/mcp` | The password is missing or wrong | Compare `RARCANE_MCP_TOKEN` with the header your app sends |
| `Host header is not allowed` | You use a name or address that rarcane doesn't know | Add it to `RARCANE_MCP_ALLOWED_HOSTS` |
| Your app hangs or reports broken JSON | It started the HTTP server instead | Make the app run `rarcane mcp`, not `rarcane` |
| The port is in use | Something else listens on `40110` | Stop it, or set `RARCANE_MCP_PORT` |

## How it works

```text
ArcaneClient  (src/arcane.rs)       calls to Arcane's web API, and its errors
      |
ArcaneService (src/app.rs)          what each action does, and the checks before a change
      |
MCP shim      (src/mcp/tools.rs)    JSON args -> service -> Value
CLI shim      (src/cli.rs)          argv -> service -> stdout
```

The app and the command line use the same `ArcaneService`, so they follow the same rules.
`src/actions.rs` is the list of everything rarcane can do. [Where things
are](docs/ARCHITECTURE.md) has more.

It uses the addresses of
[Arcane 3.6.0](https://github.com/getarcaneapp/arcane/tree/v3.6.0/backend/internal). With
`RARCANE_LEGACY_API=true` it uses the older ones.

The server answers at `/mcp`, where AI apps connect, `/health` and `/status`.

## Work on the code

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo test
cargo build --release
npm --prefix packages/arcane-rmcp run check
just template-check
```

None of these need an Arcane server. [Tests](docs/TESTING.md) says more.

### Files that change together

- `Cargo.toml`, `Cargo.lock`, `packages/arcane-rmcp/package.json`,
  `.release-please-manifest.json` and `server.json` must have the same version.
- A GitHub release holds the program that the npm package downloads.
- Docker images are at `ghcr.io/dinglebear-ai/rarcane:<version>`.
- The plugin must start `rarcane mcp`, not the HTTP server.
- `plugins/rarcane/` has no hooks. `scripts/validate-plugin-layout.sh` fails if a `hooks/`
  folder comes back.
- This README is written by hand and copied into the npm package: run
  `node packages/arcane-rmcp/scripts/sync-readme.js` after you change it.

## Names

The project has a few names:

| What | Name |
|---|---|
| Repository | `dinglebear-ai/rarcane` |
| Command and Rust package | `rarcane` |
| npm package | `@dinglebear/rarcane`, with the command `rarcane` |
| MCP registry | `ai.dinglebear/rarcane` |
| Tools | `arcane_*` |
| Settings folder | `~/.rarcane`, or `/data` in containers |
| Settings | `RARCANE_*`, `RARCANE_MCP_*`, and `ARCANE_RMCP_*` for the npm package |

## Related servers

More MCP servers from Dinglebear:

- [labby](https://github.com/dinglebear-ai/labby): puts all your MCP servers behind one address.
- [rapprise](https://github.com/dinglebear-ai/rapprise): sends notifications through Apprise, to Slack, email, Telegram and many more.
- [rgotify](https://github.com/dinglebear-ai/rgotify): sends push notifications through Gotify.
- [runifi](https://github.com/dinglebear-ai/runifi): looks after a UniFi network.
- [rtailscale](https://github.com/dinglebear-ai/rtailscale): manages the devices, users and keys of a Tailscale network.
- [unraid](https://github.com/dinglebear-ai/unraid): looks after an Unraid server.
- [synapse](https://github.com/dinglebear-ai/synapse): looks after Docker and files on several computers over SSH.
- [yarr](https://github.com/dinglebear-ai/yarr): works with Sonarr, Radarr, Prowlarr, Plex and other media apps.
- [ytdl-rmcp](https://github.com/dinglebear-ai/rytdl): downloads videos and their details.
- [cortex](https://github.com/dinglebear-ai/cortex): collects and searches the logs of your computers.
- [axon](https://github.com/dinglebear-ai/axon): reads websites and searches what it found.
- [lumen](https://github.com/dinglebear-ai/lumen): searches code by meaning, on your own computer.
- [soma](https://github.com/dinglebear-ai/soma): the base for building servers like these.

## More docs

- [All docs](docs/README.md)
- [Quickstart](docs/QUICKSTART.md), step by step.
- [Sign-in with Google](docs/AUTH.md).
- [Every tool](docs/API.md), and what it needs.
- [The skill](plugins/rarcane/skills/rarcane/SKILL.md) that teaches an assistant to use it.

## License

The parts written by Dinglebear are licensed under [AGPL-3.0-only](LICENSE). If your
organization needs other terms, you can get a separate commercial license. Code from
others keeps its own license. See
[LICENSING.md](https://github.com/dinglebear-ai/rarcane/blob/main/LICENSING.md).
