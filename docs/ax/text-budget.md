# What agents load at startup

The local MCP server sends 4,672 bytes before the first call. The previous build sent 4,679. This measures serialized tool definitions and instructions. It cannot predict the host's token count, cache behavior or the number of calls an agent makes.

| Text | Previous | Current | Limit |
| --- | ---: | ---: | ---: |
| Instructions | 924 B | 892 B | 2,500 characters |
| Four tool definitions | 3,755 B | 3,780 B | 3,800 B |
| Combined | 4,679 B | 4,672 B | 4,700 B |

Keep operation details in search, the installed guide and the API reference. A workflow example belongs at startup only if agents need it before choosing a tool. Verify changes on unseen tasks before claiming lower agent cost.

## Checks

- `the_default_surface_keeps_four_tools_within_the_startup_budget` checks the same four tool names and both byte limits for local and attached sessions.
- `the_instructions_fit_what_claude_code_passes_on` checks the character limit for both sessions.
- `agent-text` compares the served local text to the [hash and budgets](../../xtask/checks/agent-text-hash.txt), scans for benchmark-specific names and requires a [reason for each change](text-changes.md).
- `every_name_in_the_always_on_text_exists` checks operation names and the available arguments for local and attached tools.
