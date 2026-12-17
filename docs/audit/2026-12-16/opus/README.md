# Agent entry points: three improvements each (Opus, 2026-12-16)

**Verdict.** The agent surfaces are careful about safety inside `do`, but the paths around it are not held to the same bar. Fix these first:

1. **MCP-only agents cannot produce STEP, ODB++, IPC-2581, netlists or schematic PDFs.** The kicad-cli tree is reachable only from a shell. See K-CLI-05.
2. **Script reads mix units silently.** `kelvin.pads()` returns nm, and `kelvin.find({kind:'pad'})` returns mm. See K-JS-01.
3. **`kelvin ax check --fail-on` passes a check that never ran.** See K-AX-02.
4. **`pcb update`, `pcb autoroute` and `pcb stitch` write without the checked-save gate.** Some of them write and then exit non-zero. See K-CLI-06.
5. **The `--full-tools` MCP surface is too large for clients.** It lists 676 tools in about 0.57 MB. See K-MCP-01. On the same surface, `open` silently drops unsaved work. See K-MCP-03.

Status probes at 17:09 mark K-CLI-01 (`--help` everywhere) and K-CLI-02 (hidden commands listed) as already present in the working tree. K-OP-DTS (typed operation arguments) is partly present. Another session wrote those changes while this audit ran.

## Files

| File | What it holds |
| --- | --- |
| [entries.json](entries.json) | Every entry point, each with exactly three ranked improvements. Each improvement has a `rec` id, an entry-specific `why_here`, a value, a batch and a status. |
| [recommendations.json](recommendations.json) | 61 recommendations with stable ids. Each has the problem, file:line evidence, the fix, the verification, the risk, a status probe and how many entries use it. |
| [coverage.json](coverage.json) | Counts by family, exclusions with reasons, IPC coverage and per-signal totals for the engine operations. |
| [ops_signals.json](ops_signals.json) | Per-operation evidence for the 667 engine operations: the source line and every signal that applies. |
| [batches/INDEX.md](batches/INDEX.md) | Eight implementation batches for workers, each self-contained with rules, evidence and per-operation lists. |
| `extract_ops.py`, `op_signals.py`, `catalogue.py`, `build_entries.py`, `make_batches.py` | Scripts that regenerate everything from the tree. Run them in the order in `build_entries.py`'s docstring, then `make_batches.py`. |

## Batches ready for workers

| Batch | Scope | Recs | Top value | Notes |
| --- | --- | --- | --- | --- |
| [B03](batches/B03-cli-runners.md) | CLI runners, kicad-cli tree | 11 | 4 | K-CLI-05 needs its own worker. K-CLI-01 and K-CLI-02 only need verifying and committing. |
| [B04](batches/B04-script-api.md) | Script API | 13 | 4 | Start with K-JS-01 (units). Coordinate with the owner of the new `operation_types.rs`. |
| [B02](batches/B02-shell-ax.md) | `kelvin ax` | 4 | 4 | Independent and small. |
| [B01](batches/B01-mcp-surfaces.md) | MCP surfaces, do keys | 16 | 4 | **Decide first:** delete or keep `--full-tools` (K-MCP-01) and the legacy surface (K-MCP-14). Deleting a surface drops K-MCP-02, K-MCP-03 and K-MCP-04. |
| [B05](batches/B05-op-schema.md) | Op schemas: enum, unit, JSON shape, undo | 4 | 4 | Lists every affected operation with its source line. |
| [B08](batches/B08-ipc-python.md) | IPC API, Python | 6 | 3 | K-IPC-01 needs the KiCad source on the PC. |
| [B06](batches/B06-op-wording.md) | Op wording: omitted args, dialog words | 3 | 2 | Text only. Any order. |
| [B07](batches/B07-op-discovery.md) | Examples, return shapes, search needs, typed calls | 4 | 2 | Generate these. Do not hand-write 642 examples. |

## Coverage

900 entries, each with exactly three distinct improvements. `build_entries.py` refuses to write output otherwise.

| Family | Entries | How they were enumerated |
| --- | --- | --- |
| Engine operations (do plan, kelvin.apply/query, edit/query tools, `kelvin ax query`, --full-tools) | 667 | `extract_ops.py` parses every `CommandDef`, `QueryDef`, `ProjectOpDef`, `StepDef` and `VcsCommandDef` and resolves the six registries: 440 commands, 151 queries, 10 Git queries, 22 Git commands, 22 project operations and 22 route steps. |
| Script API (`kelvin.*`) | 67 | Keys of the frozen `kelvin` object in `crates/plugins/src/prelude.js:587-666`, checked against `kelvin.d.ts`. |
| kicad-cli-compatible tree | 43 | The 41 leaf job commands of `cli::tree()`, plus `jobset run` and `version`. |
| Kelvin CLI commands | 35 | The routes in `crates/cli/src/main.rs`, `KELVIN_COMMANDS`, the subcommands of plugin and lib, and the hidden studio and sim routes. |
| MCP tools | 37 | v2 local (4), v2 attached (4), legacy local (10), legacy attached (9), full tools (9 base plus one project_* group entry). The 667 per-operation full-tools rows are counted under engine operations. |
| `do` modes | 15 | `TAKES` in `crates/ax/src/do_tool/parse.rs:27` plus path, create and recover. |
| `kelvin ax` shell | 12 | `COMMANDS` in `crates/ax/src/ax/shell.rs`, plus root, `setup --print` and `setup --install`. |
| IPC API | 13 | 10 Kelvin extensions, 2 requests declared in the proto but not handled, and the transport. |
| Python | 2 | The pcbnew compatibility module and the plugin worker. |
| Guides and discovery | 9 | SKILL.md, workflows, kelvin.d.ts, v2 and legacy instructions, the attach brief, the search corpus, kelvin.help and the search-needs tables. |

**Exclusions.** 70 KiCad IPC messages are exact ports covered by the xtask kipy oracle. The porting rule forbids per-message behaviour changes, so their improvements sit on `IPC.transport`; `coverage.json` lists every member. Five script helpers (`mm`, `mil`, `toMm`, `toMil`, `log`) are pure conversions and logging. No app GUI action, palette command or keymap is audited, because agents reach the app only through attach. The app side of the attach wire protocol (`crates/app/src/shell/attach`) was read only where the CLI forwards into it.

## How the three per entry were chosen

Hand-audited entries (MCP, do, shell, CLI, script API, IPC, guides) take recommendations verified in source. A recommendation is mapped to an entry only when it applies to that entry, and `why_here` says how.

Each engine operation takes its three highest-ranked source facts from `op_signals.py`, in this order:

1. Choices described in prose but missing from the schema enum.
2. A length argument with no unit.
3. A JSON argument with no shape.
4. Not undoable but not marked.
5. An optional argument whose omission is not explained.
6. A description written in dialog-widget words.
7. No example in `operation_guide`.
8. No output description.
9. No search-need row.
10. An untyped `kelvin.d.ts` call.
11. A full-tools row.

For about 430 operations the three are the generic discovery items 7 to 9. These are true but low value (2 or below) and sit in batch B07. Only 4 operations show the unit defect and 4 the enum defect, so the registries are in better shape than the generic items suggest.

Within each entry, ranks follow value. An item already present in the working tree sorts last.

## Limits

- I did not build, run a binary or start a server, as instructed. Every claim comes from reading source on branch v02, untracked files included, between 16:44 and 17:09. "Addressed in the working tree" means the code is present, not that it compiles or passes tests.
- Another session edited the files under audit during this run, including `crates/cli/src/help.rs`, `crates/ax/src/cli/mod.rs`, `crates/plugins/src/operation_types.rs`, `crates/cli/src/main.rs` and `crates/cli/src/session.rs`. Line numbers were rechecked at 17:09. Workers should re-read the cited lines before editing, then rerun `build_entries.py` to refresh the status probes.
- The 0.57 MB full-tools size counts names, titles, descriptions and argument descriptions only. The real tools/list is larger.
- K-IPC-01 depends on whether KiCad 10.0.8 handles UpdateBoardStackup and RefreshEditor. That source is on the PC, not on this Mac.
- Signal heuristics (enum in prose, unit words, dialog words) can miss cases. Each flagged row quotes the description so a worker can reject a false positive.
- The earlier audits (`~/kelvin-build/release-exec/agent-1215/opus-all.md`, `docs/progress/agent-sweep-1215.md`) were not used as sources.
