---
title: "Every tool"
created: "2026-07-30"
updated: "2027-01-02"
---

# Every tool

rarcane has 144 tools. 140 do one thing in Arcane each, and 4 are about rarcane itself. A
tool's name is `arcane_`, the group and the action, with `_` for each `-`: the action
`check-all` of the group `image-update` is `arcane_image_update_check_all`.

## Call a tool

| Field | What it is |
|---|---|
| `envId` | The environment: one computer with Docker that Arcane manages. `arcane_environment_list` gives you the IDs |
| `id` | The one thing you mean: a container, project, image and so on |
| `params` | Everything else: filters, what to create, and `confirm` |

```json
{"name":"arcane_container_list","arguments":{"envId":"<id>","params":{"status":"running","limit":10}}}
```

On the command line, the same call is:

```bash
rarcane call --action container --subaction list --env-id <id> --params-json '{"status":"running","limit":10}'
```

Each tool refuses fields it doesn't know. Its description lists what it accepts, and
`arcane_help` lists all tools. For one group, call `arcane_help` with
`{"family":"container"}`.

### Long lists

Most lists give you 50 items at a time. Use `limit` (up to 200) and `offset` to get more.
`query` searches, and `sort_order` sorts. Answers over about 40 KB are cut short.

### Say yes to a change

Actions marked "needs a yes" do nothing without `"confirm": true` in `params`, or
`--confirm` on the command line.

## The full list

"Change" means that the app needs the permission `rarcane:write`. All others need
`rarcane:read`. "Arcane 3" means that the action doesn't work with an older Arcane.

### `environment`

The computers with Docker that Arcane manages.

| Action | Needs | Notes |
|---|---|---|
| `list` |  |  |
| `get` | `id` or `envId` |  |
| `create` |  | Change |
| `update` | `id` or `envId` | Change |
| `delete` | `id` or `envId` | Change, needs a yes |
| `test` | `id` or `envId` |  |
| `version` | `id` or `envId` | Arcane 3 |
| `sync` | `id` or `envId` | Change, needs a yes, Arcane 3 |

### `project`

Compose projects.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` |  |
| `get` | `envId`, `id` |  |
| `create` | `envId` | Change |
| `update` | `envId`, `id` | Change |
| `up` | `envId`, `id` | Change |
| `down` | `envId`, `id` | Change, needs a yes |
| `restart` | `envId`, `id` | Change, needs a yes |
| `pull` | `envId`, `id` | Change |
| `destroy` | `envId`, `id` | Change, needs a yes |
| `redeploy` | `envId`, `id` | Change, needs a yes |
| `build` | `envId`, `id` | Change |
| `counts` | `envId` | Arcane 3 |
| `tags` | `envId` | Arcane 3 |
| `references` | `envId` | Arcane 3 |
| `revisions` | `envId`, `id` | Arcane 3 |
| `runtime` | `envId`, `id` | Arcane 3 |
| `updates` | `envId`, `id` | Arcane 3 |
| `list-backups` | `envId`, `id` | Arcane 3 |
| `backup-options` | `envId`, `id` | Arcane 3 |
| `backup-policies` | `envId`, `id` | Arcane 3 |
| `archive` | `envId`, `id` | Change, needs a yes, Arcane 3 |
| `unarchive` | `envId`, `id` | Change, needs a yes, Arcane 3 |

### `container`

Containers.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` |  |
| `get` | `envId`, `id` |  |
| `create` | `envId` | Change |
| `start` | `envId`, `id` | Change |
| `stop` | `envId`, `id` | Change, needs a yes |
| `restart` | `envId`, `id` | Change, needs a yes |
| `update` | `envId`, `id` | Change |
| `delete` | `envId`, `id` | Change, needs a yes |
| `stats` | `envId` |  |
| `processes` | `envId`, `id` | Arcane 3 |
| `pause` | `envId`, `id` | Change, needs a yes, Arcane 3 |
| `unpause` | `envId`, `id` | Change, needs a yes, Arcane 3 |

### `image`

Images.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` |  |
| `get` | `envId`, `id` |  |
| `pull` | `envId` | Change |
| `delete` | `envId`, `id` | Change, needs a yes |
| `prune` | `envId` | Change, needs a yes |
| `scan` | `envId`, `id` | Change |
| `counts` | `envId` | Arcane 3 |
| `builds` | `envId` | Arcane 3 |
| `build-status` | `envId`, `id` | Arcane 3 |
| `history` | `envId`, `id` | Arcane 3 |

### `network`

Docker networks.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` |  |
| `get` | `envId`, `id` |  |
| `create` | `envId` | Change |
| `delete` | `envId`, `id` | Change, needs a yes |
| `prune` | `envId` | Change, needs a yes |
| `counts` | `envId` | Arcane 3 |
| `topology` | `envId` | Arcane 3 |

### `volume`

Volumes and their backups.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` |  |
| `get` | `envId`, `id` |  |
| `create` | `envId` | Change |
| `delete` | `envId`, `id` | Change, needs a yes |
| `prune` | `envId` | Change, needs a yes |
| `browse` | `envId`, `id` |  |
| `list-backups` | `envId`, `id` |  |
| `create-backup` | `envId`, `id` | Change |
| `delete-backup` | `envId`, `params.backupId` | Change, needs a yes |
| `restore` | `envId`, `id`, `params.backupId` | Change, needs a yes |
| `restore-files` | `envId`, `id`, `params.backupId` | Change, needs a yes |
| `counts` | `envId` | Arcane 3 |
| `sizes` | `envId` | Arcane 3 |
| `usage` | `envId`, `id` | Arcane 3 |
| `backup-policy` | `envId`, `id` | Arcane 3 |

### `system`

One environment as a whole.

| Action | Needs | Notes |
|---|---|---|
| `prune` | `envId` | Change, needs a yes |
| `start-all` | `envId` | Change |
| `stop-all` | `envId` | Change, needs a yes |
| `docker-info` | `envId` |  |
| `convert` | `envId` |  |
| `health` |  | Arcane 3 |
| `ready` |  | Arcane 3 |
| `disk-usage` | `envId` | Arcane 3 |
| `temperatures` | `envId` | Arcane 3 |
| `ports` | `envId` | Arcane 3 |
| `upgrade-check` | `envId` | Arcane 3 |
| `upgrade-job` | `envId` | Arcane 3 |
| `start-stopped` | `envId` | Change, needs a yes, Arcane 3 |

### `image-update`

Are there newer images?

| Action | Needs | Notes |
|---|---|---|
| `check-all` | `envId` |  |
| `check` | `envId`, `id` or `params.imageRef` |  |
| `check-batch` | `envId` |  |
| `summary` | `envId` |  |
| `refs` | `envId`, `params.imageRefs` | Arcane 3 |
| `release-notes` | `envId`, `params.imageRef` | Arcane 3 |

### `vulnerability`

Known security problems in your images.

| Action | Needs | Notes |
|---|---|---|
| `summary` | `envId` |  |
| `list` | `envId` |  |
| `scanner-status` | `envId` |  |
| `ignore` | `envId` | Change |
| `unignore` | `envId`, `id` | Change |
| `list-ignored` | `envId` |  |

### `registry`

Places that images come from.

| Action | Needs | Notes |
|---|---|---|
| `list` |  |  |
| `get` | `id` |  |
| `create` |  | Change |
| `update` | `id` | Change |
| `delete` | `id` | Change, needs a yes |
| `test` | `id` |  |
| `usage` |  | Arcane 3 |
| `repositories` | `id` | Arcane 3 |
| `tags-list` | `id`, `params.repository` | Arcane 3 |

### `gitops`

Projects that Arcane keeps the same as a Git repo.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` |  |
| `get` | `envId`, `id` |  |
| `create` | `envId` | Change |
| `update` | `envId`, `id` | Change |
| `delete` | `envId`, `id` | Change, needs a yes |
| `sync` | `envId`, `id` | Change, needs a yes |
| `status` | `envId`, `id` |  |
| `browse` | `envId`, `id` |  |
| `backup-history` | `envId`, `id` | Arcane 3 |

### `job`

Tasks that Arcane runs by itself.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` | Arcane 3 |
| `schedules` | `envId` | Arcane 3 |
| `runs` | `envId`, `id` | Arcane 3 |

### `activity`

What an environment has been doing.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` | Arcane 3 |
| `get` | `envId`, `id` | Arcane 3 |

### `event`

Events from Docker and Arcane.

| Action | Needs | Notes |
|---|---|---|
| `list` | `envId` | Arcane 3 |
| `stats` |  | Arcane 3 |

### `backup`

Backups of an environment.

| Action | Needs | Notes |
|---|---|---|
| `history` | `envId` | Arcane 3 |
| `stats` | `envId` | Arcane 3 |

### `updater`

Automatic updates.

| Action | Needs | Notes |
|---|---|---|
| `status` | `envId` | Arcane 3 |
| `overview` | `envId` | Arcane 3 |
| `history` | `envId` | Arcane 3 |

### `swarm`

Docker Swarm.

| Action | Needs | Notes |
|---|---|---|
| `status` | `envId` | Arcane 3 |
| `nodes` | `envId` | Arcane 3 |
| `node` | `envId`, `id` | Arcane 3 |
| `node-tasks` | `envId`, `id` | Arcane 3 |
| `services` | `envId` | Arcane 3 |
| `service-tasks` | `envId`, `id` | Arcane 3 |
| `stacks` | `envId` | Arcane 3 |
| `stack` | `envId`, `id` | Arcane 3 |
| `stack-tasks` | `envId`, `id` | Arcane 3 |
| `stack-services` | `envId`, `id` | Arcane 3 |
| `tasks` | `envId` | Arcane 3 |

`system convert` turns a `docker run` command into a Compose file and changes nothing. What
`create` and `update` accept in `params` is what Arcane itself accepts.

## Tools about rarcane

| Tool | What it does |
|---|---|
| `arcane_help` | Lists every action. Needs no permission |
| `arcane_status` | Says that rarcane works. It doesn't ask Arcane |
| `arcane_elicit_name` | Asks for your name and greets you. An example of a tool that asks a question |
| `arcane_scaffold_intent` | Asks what kind of server you want to build, and returns a plan. Changes nothing |

The last two only work in an app, and only in one that can show questions.

## The older `arcane` tool

`{"name":"arcane","arguments":{"action":"container","subaction":"list","envId":"<id>"}}`
still works for apps that were set up with it. It follows the same rules, but it is no longer
listed.

## Addresses

| Address | Password | What it gives |
|---|---|---|
| `/mcp` | Yes, unless rarcane only listens on your own computer | Where AI apps connect |
| `/health` | No | `{"status":"ok"}`: rarcane runs. It doesn't ask Arcane |
| `/status` | No | The name, the version and `"transport":"http"` |

rarcane has no web API of its own, because Arcane has one. [The contract between the tools
and the code](MCP_SCHEMA.md) is made from the code.
