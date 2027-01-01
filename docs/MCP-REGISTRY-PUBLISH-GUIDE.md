---
title: "MCP Registry Publishing Guide"
created: "2026-07-30"
updated: "2026-07-30"
---

# MCP Registry Publishing Guide

This guide explains how to publish your MCP server to the
[official MCP registry](https://modelcontextprotocol.io/registry/quickstart)
using the `server.json` manifest at the repo root.

<!-- TEMPLATE: This entire guide is reusable as-is. The only values you need to
     change are your domain name, GitHub org/username, and service name.
     Search for "TEMPLATE:" in server.json to find the fields that need updating. -->

---

## Prerequisites

- You own the domain used in the `name` field (e.g. `tv.nashost` in `tv.nashost/rarcane-mcp`)
- Your Docker image is published to a container registry (e.g. `ghcr.io`)
- Your GitHub repo is public

---

## Step 1 — Update server.json

Edit `server.json` in the repo root. Every field marked `TEMPLATE:` must be replaced:

| Field | Replace with |
|---|---|
| `name` | `yourdomain.com/your-service-mcp` (you must own the domain) |
| `title` | Human-readable display name, e.g. "My Service MCP" |
| `description` | One sentence about what your server does |
| `repository.url` | Your GitHub repo URL |
| `packages[0].identifier` | Your full OCI image ref: `ghcr.io/org/repo:version` |
| `environmentVariables[].name` | Your service's actual env var names |
| `environmentVariables[].description` | User-visible descriptions for registry UI |
| `remotes[0].url` | Your hosted `/mcp` endpoint (or remove `remotes` if not hosting publicly) |

---

## Step 2 — Install mcp-publisher

```bash
# Linux amd64
curl -fsSL \
  "https://github.com/modelcontextprotocol/registry/releases/latest/download/mcp-publisher_linux_amd64.tar.gz" \
  | tar xz mcp-publisher
chmod +x mcp-publisher
```

For other platforms, check the
[releases page](https://github.com/modelcontextprotocol/registry/releases).

---

## Step 3 — Authenticate

### Option A: DNS-based (domain ownership proof — preferred for named namespaces)

```bash
./mcp-publisher login dns \
  --domain yourdomain.com \
  --private-key "$MCP_PRIVATE_KEY"
```

The private key must correspond to a DNS TXT record you publish at
`_mcp.<yourdomain.com>`. See the registry docs for the exact TXT record format.

### Option B: GitHub OAuth

```bash
./mcp-publisher login github
```

This grants you the `github.com/<your-username>/` namespace automatically,
e.g. `github.com/dinglebear-ai/rarcane`.

---

## Step 4 — Publish

```bash
./mcp-publisher publish
```

This reads `server.json` from the current directory and submits it to the registry.
On success, your server appears at:
`https://registry.modelcontextprotocol.io/servers/<your-name>`

---

## Step 5 — Automate via CI (recommended)

The `docker-publish.yml` workflow in this template already includes a publish step
that runs automatically when you push a version tag (e.g. `v1.2.3`).

The relevant workflow snippet:

```yaml
- name: Set version in server.json
  run: |
    VERSION="${GITHUB_REF_NAME#v}"
    jq --arg v "$VERSION" \
       --arg img "ghcr.io/dinglebear-ai/rarcane:${VERSION}" \
       '.version = $v | .packages[0].identifier = $img | .packages[0].version = $v' \
       server.json > server.tmp && mv server.tmp server.json

- name: Publish to MCP registry
  env:
    MCP_PRIVATE_KEY: ${{ secrets.MCP_PRIVATE_KEY }}
  run: |
    ./mcp-publisher login dns --domain yourdomain.com --private-key "$MCP_PRIVATE_KEY"
    ./mcp-publisher publish
```

Add `MCP_PRIVATE_KEY` as a GitHub repository secret.

---

## Version management

`server.json` is synchronized with the intended release version in the
release-please PR. Do not manually edit the package identifier or create a
version tag to bypass the release gate.

The active release process uses release-please to synchronize `server.json`,
Cargo and npm metadata. The hosted reusable `release.yml` then stages native
assets, publishes npm using trusted OIDC and finalizes the original draft.
The published release triggers the separate Docker and MCP registry workflows.
See [CI and release recovery](CI.md) for the exact caller and recovery inputs.

---

## Troubleshooting

### "Name not in your namespace"

You must authenticate for the domain or GitHub user that prefixes your server name.
If your `name` is `tv.nashost/rarcane-mcp`, you must authenticate with DNS for
`tv.nashost`. If your `name` is `github.com/dinglebear-ai/rarcane`, use GitHub OAuth.

### "Invalid schema"

Run the JSON through the schema validator:

```bash
npx @modelcontextprotocol/registry-validator server.json
```

### "Image not found"

The `packages[0].identifier` OCI image must be publicly pullable before you publish.
Push to GHCR first, then publish to the registry.

---

## Registry namespace summary

| Namespace format | Auth method |
|---|---|
| `yourdomain.com/<name>` | DNS TXT record proof |
| `github.com/<org>/<name>` | GitHub OAuth |
| `tv.nashost/<name>` | DNS TXT record (author's domain — do not use) |

<!-- TEMPLATE: Remove the tv.nashost row from the table above if you don't own that domain. -->
