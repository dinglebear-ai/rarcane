---
name: rarcane
description: Use when the user wants to inspect or manage Arcane Docker resources through rarcane, including projects, containers, images, networks, volumes, registries, vulnerability scans, image updates, environments, system operations, or GitOps syncs.
---

# rarcane

Use individually named `arcane_*` MCP tools for Arcane Docker management. Prefer read actions first. For destructive actions, explain the likely effect and pass `params.confirm=true` only after the user has clearly asked for the operation.

## Common Calls

```text
mcp__rarcane__arcane_status()
mcp__rarcane__arcane_elicit_name()
mcp__rarcane__arcane_scaffold_intent()
mcp__rarcane__arcane_container_list(envId="default")
mcp__rarcane__arcane_project_list(envId="default")
mcp__rarcane__arcane_system_docker_info(envId="default")
mcp__rarcane__arcane_container_stop(envId="default", id="nginx", params={"confirm":true})
```

## Domains

`elicit_name` and `scaffold_intent` are MCP-only elicitation workflows. The
latter returns a side-effect-free planning contract; it does not grant file
mutation permission.

| Domain | Typical Read Actions | Typical Write Actions |
|---|---|---|
| `environment` | `list`, `get`, `test`, `version` | `create`, `update`, `delete`, `sync` |
| `project` | `list`, `get`, `counts`, `tags`, `references`, `revisions`, `runtime`, `updates`, `list-backups`, `backup-options`, `backup-policies` | `create`, `update`, `up`, `down`, `restart`, `pull`, `destroy`, `redeploy`, `build`, `archive`, `unarchive` |
| `container` | `list`, `get`, `stats`, `processes` | `create`, `start`, `stop`, `restart`, `update`, `delete`, `pause`, `unpause` |
| `image` | `list`, `get`, `counts`, `builds`, `build-status`, `history` | `pull`, `delete`, `prune`, `scan` |
| `network` | `list`, `get`, `counts`, `topology` | `create`, `delete`, `prune` |
| `volume` | `list`, `get`, `browse`, `list-backups`, `counts`, `sizes`, `usage`, `backup-policy` | `create`, `delete`, `prune`, `create-backup`, `delete-backup`, `restore`, `restore-files` |
| `system` | `docker-info`, `convert`, `health`, `ready`, `disk-usage`, `temperatures`, `ports`, `upgrade-check`, `upgrade-job` | `prune`, `start-all`, `stop-all`, `start-stopped` |
| `image-update` | `check-all`, `check`, `check-batch`, `summary`, `refs`, `release-notes` | none |
| `vulnerability` | `summary`, `list`, `scanner-status`, `list-ignored` | `ignore`, `unignore` |
| `registry` | `list`, `get`, `test`, `usage`, `repositories`, `tags-list` | `create`, `update`, `delete` |
| `gitops` | `list`, `get`, `status`, `browse`, `backup-history` | `create`, `update`, `delete`, `sync` |
| `job` | `list`, `schedules`, `runs` | none |
| `activity` | `list`, `get` | none |
| `event` | `list`, `stats` | none |
| `backup` | `history`, `stats` | none |
| `updater` | `status`, `overview`, `history` | none |
| `swarm` | `status`, `nodes`, `node`, `node-tasks`, `services`, `service-tasks`, `stacks`, `stack`, `stack-tasks`, `stack-services`, `tasks` | none |

## Safety

- Never pass Arcane API keys through MCP arguments.
- Do not call destructive subactions without explicit user intent.
- Include `envId` for environment-scoped actions.
- Use `arcane_help(family="container")` or the schema resource when unsure.
- Each domain/subaction below maps to `arcane_<domain>_<operation>` with hyphens replaced by underscores. 144 tools are discoverable.
- For supported filters, pagination and body fields, inspect the specific operation schema; do not invent parameters. Older clients can still call the legacy `arcane` dispatcher.
