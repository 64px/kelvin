# What agents load at startup

The local MCP server sends 4,694 bytes before the first call. The previous build sent 4,672. This measures serialized tool definitions and instructions. It cannot predict the host's token count, cache behavior or the number of calls an agent makes. Codex 0.177.3 defers MCP tools and shows an agent only the first 247 characters of the instructions until it loads one, so those characters carry the layout steer.

| Text | Previous | Current | Limit |
| --- | ---: | ---: | ---: |
| Instructions | 892 B | 1,339 B | 2,500 characters |
| Four tool definitions | 3,780 B | 3,355 B | 3,400 B |
| Combined | 4,672 B | 4,694 B | 4,700 B |

Keep operation details in search, the installed guide and the API reference. A workflow example belongs at startup only if agents need it before choosing a tool. Verify changes on unseen tasks before claiming lower agent cost.

## Checks

- `the_default_surface_keeps_four_tools_within_the_startup_budget` checks the same four tool names and both byte limits for local and attached sessions.
- `the_instructions_fit_what_claude_code_passes_on` checks the character limit for both sessions.
- `agent-text` compares the served local text to the [hash and budgets](../../xtask/checks/agent-text-hash.txt), scans for benchmark-specific names and requires a [reason for each change](text-changes.md).
- `every_name_in_the_always_on_text_exists` checks operation names and the available arguments for local and attached tools.
