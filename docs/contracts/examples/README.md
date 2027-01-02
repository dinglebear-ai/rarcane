# Example plans

Plans that follow `docs/contracts/scaffold-intent.schema.json`:

| File | What it plans |
|---|---|
| `scaffold-intent-upstream-client.json` | A server that passes calls on to another service. It needs MCP and a command line |
| `scaffold-intent-application-platform.json` | A program with its own data. It needs a web API, a command line, MCP and a web page |

Check them with:

```bash
just scaffold-contract-check
```

They are only plans. They give nobody permission to change files.
