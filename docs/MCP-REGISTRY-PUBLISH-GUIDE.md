---
title: "MCP registry"
created: "2026-07-30"
updated: "2027-01-02"
---

# MCP registry

The [MCP registry](https://modelcontextprotocol.io/registry/quickstart) is a public list of
MCP servers. rarcane is in it as `ai.dinglebear/rarcane`. The entry comes from `server.json`
in the main folder of this repo.

## It happens by itself

When a release is published, `.github/workflows/mcp-registry.yml` sends `server.json` to the
registry. It proves that we own `dinglebear.ai` with the secret `MCP_PRIVATE_KEY`, which
belongs to a DNS record of that domain. Don't change the version in `server.json` by hand:
release-please does that.

To send it again, for example after the registry was down:

```bash
gh workflow run mcp-registry.yml --repo dinglebear-ai/rarcane --ref main \
  -f ref=main -f expected-version=vX.Y.Z
```

## Change the entry

- `description` must be the same text as in `Cargo.toml`, in the npm package and in the first
  paragraph of the README.
- `packages` names the npm package and the settings people need. Mark secrets with
  `"isSecret": true`.
- The npm package must have `"mcpName": "ai.dinglebear/rarcane"`, or the registry refuses
  it.

## When it fails

| Message | Why | What to do |
|---|---|---|
| The name isn't in your namespace | The key doesn't belong to `dinglebear.ai` | Check `MCP_PRIVATE_KEY` and the DNS record |
| The schema isn't right | A field in `server.json` is wrong or missing | Compare it with the schema named in `$schema` |
| The package isn't found | The npm package of that version isn't out yet | Publish it first, then run the workflow again |
