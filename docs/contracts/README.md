# JSON contracts

`scaffold-intent.schema.json` describes the plan that the tool `arcane_scaffold_intent`
returns. The tool asks what kind of MCP server you want to build, and hands the answers on
as JSON. The plan is only a plan: it gives nobody permission to change files.

Two plans as [examples](examples/README.md):

- `examples/scaffold-intent-upstream-client.json`
- `examples/scaffold-intent-application-platform.json`

The [notes on how it was designed](../specs/scaffold-intent-handoff.md) say more.

Check the schema and the examples with:

```bash
just scaffold-contract-check
```
