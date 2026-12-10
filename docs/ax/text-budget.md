# The always-on text budget

Every agent session pays for the MCP `instructions` and the `tools/list` reply before its first call. Both are capped in tests, and the caps are the budget:

| Text | Cap | A5 measured | Before A5 (int/A-2) |
| --- | --- | --- | --- |
| `instructions` | 2,500 characters | 2,478 B (2,478 chars, local; 2,369 attached) | 3,876 B |
| `tools/list` | 4,500 bytes | 4,481 B | 4,440 B |
| Sum | 7,000 bytes | 6,959 B | 8,316 B |

Why 2,500: Claude Code is reported to cut MCP server instructions at about 4,096 characters (unverified here). 2,500 stays well under that cut with room for the local and attached starts to differ. The old cap was 4,096 characters; A5 lowered it to 2,500 because the text it replaced spent its extra length on reference detail (default fields by kind, DRC item shapes, query names, schematic commands, shell export lines) that `search` now returns on demand.

Enforcement:

- `the_instructions_fit_what_claude_code_passes_on` (kelvin-ax): both instruction variants at most 2,500 characters.
- `the_default_surface_is_four_tools_within_4500_bytes` (kelvin-cli): local and attached `tools/list` at most 4,500 B, each sum with its instructions at most 7,000 B.
- `cargo xtask agent-text`: pins the hash and byte counts of the served text (`xtask/checks/agent-text-hash.txt`, ceilings 4,500 B and 7,000 B), fails on benchmark names (`xtask/checks/agent-text-deny.txt`), and requires a reason line in `docs/ax/text-changes.md` for every pin.
- `every_name_in_the_always_on_text_exists` (kelvin-cli): every `kelvin.*`, `board.*`, `zone.*` and `item.*` name in the instructions and descriptions resolves in the reference or the JS prelude, and the `do` arguments the text names exist in its schema.
- `the_text_does_not_name_a_benchmark_part` (kelvin-cli): no benchmark part or task name in the always-on text.

The rule for new sentences: a sentence enters the always-on text only with a measured effect on an unseen job, never because a benchmark task failed.

Measurement: no arm was measured for A5. The package's step 6 (old text, new text, and no-instructions arms on the weekly plan) was not run, by the orchestrator's ruling of 2026-12-09 (`EXECUTION.md` section 5: no paid agent run while the plan is built). The new text ships on design grounds; its measurement is two arms of the one campaign that runs after the whole release is merged. The numbers above are byte counts from a real `kelvin mcp` session, not agent outcomes.
