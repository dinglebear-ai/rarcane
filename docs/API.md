---
title: "rarcane API"
created: "2026-07-30"
updated: "2026-07-30"
---

# rarcane API

`rarcane` exposes 144 named MCP operations and equivalent CLI commands.

## MCP Tools

Use `arcane_<domain>_<operation>` with hyphens replaced by underscores, or standalone `arcane_status`, `arcane_help`, `arcane_elicit_name`, and `arcane_scaffold_intent`. Operation schemas list required and optional fields. `arcane_help(family="container")` lists domain-specific help. The legacy `arcane` dispatcher still accepts `action` and `subaction` when called explicitly.

| Field | Type | Notes |
|---|---|---|
| `envId` | string | Required for environment-scoped operations |
| `id` | string | Required for single-resource operations |
| `params` | object | Operation-specific filters, options, required confirmation and approved body fields |

For the full discovered schema, read `rarcane://schema/mcp-tool`. Scope and confirmation enforcement remain the same as CLI parity.

## Action Domains

| Action | Subactions |
|---|---|
| `help` | optional domain-specific help |
| `status` | local rarcane and upstream configuration status |
| `environment` | `list`, `get`, `create`, `update`, `delete`, `test` |
| `project` | `list`, `get`, `create`, `update`, `up`, `down`, `restart`, `pull`, `destroy`, `redeploy`, `build` |
| `container` | `list`, `get`, `create`, `start`, `stop`, `restart`, `update`, `delete`, `stats` |
| `image` | `list`, `get`, `pull`, `delete`, `prune`, `scan` |
| `network` | `list`, `get`, `create`, `delete`, `prune` |
| `volume` | `list`, `get`, `create`, `delete`, `prune`, `browse`, `backup-list`, `backup-create`, `backup-delete`, `backup-restore`, `backup-restore-files` |
| `system` | `prune`, `containers-start-all`, `containers-stop-all`, `docker-info`, `convert` |
| `image-update` | `check-all`, `check`, `check-batch`, `summary` |
| `vulnerability` | `summary`, `list`, `scanner-status`, `ignore`, `unignore`, `list-ignored` |
| `registry` | `list`, `get`, `create`, `update`, `delete`, `test` |
| `gitops` | `list`, `get`, `create`, `update`, `delete`, `sync`, `status`, `browse` |

## CLI Parity

```bash
rarcane status
rarcane help container
rarcane call --action container --subaction list --env-id default
rarcane call --action container --subaction stop --env-id default --id nginx --confirm
rarcane call --action image --subaction pull --env-id default --params-json '{"image":"alpine:latest"}'
```

## Safety and Auth

- `help` is public.
- Read operations require `rarcane:read`.
- Mutating operations require `rarcane:write`.
- Destructive operations require explicit confirmation.
- Credentials are never accepted as tool parameters.
- Arcane API error strings are redacted before being returned.
