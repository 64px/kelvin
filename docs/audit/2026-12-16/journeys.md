# How much work can an agent skip?

One real board took five scripted MCP calls through delivery instead of six. The footprint change alone added 148 reply bytes. Following the whole revised guide reduced total reply bytes from 9,981 to 9,151. It gave the agent enough information to choose a footprint without another lookup. No model ran in this replay, so token savings and cost are still unknown.

[Recorded results and binary hashes](journey-results.json) · [Neon audit](neon-journeys/README.md) · [Opus coverage by family](opus-journeys/families.json) · [Opus failure probes](opus-journeys/findings.py) · [Earlier paid pilot](../../progress/access-pilot-1216.md)

## Where the work went

In the last paid pilot both tools passed four tasks. Kelvin took 80 model responses and KiCad took 46. The field logger accounted for 2,445,510 of the 2,545,295 extra tokens. Repeated reads of the growing conversation explain the gap. Kelvin used fewer tokens outside cache reads. No new paid comparison has run since these changes.

Neon checked the earlier inventory of 128 recommendations. It found code for 110, partial coverage for 12 and six open. Those are source assessments on a moving branch. The new runtime checks below cover a smaller set. Opus traced repeated work from project creation to fabrication and tested failures separately. Both audits predate some fixes.

## Measurements on the Mac

| Measure | Before | After |
|---|---:|---:|
| Script requests with the desired helper first | 40/74 | 54/74 |
| Script requests with it in the first three | 58/74 | 74/74 |
| Engine requests with the desired operation first | 261/677 | 263/677 |
| Engine requests with it in the first three | 427/677 | 427/677 |
| Engine requests with it in the first five | 488/677 | 489/677 |
| Selected export, discovery, preview and safety checks | 5/27 | 27/27 |
| Design calls, old and revised workflow | 6 | 5 |
| Total reply bytes for those calls | 9,981 | 10,129 |

The design rows above isolate the change to the library lookup. The search sets were visible during development. The 27 checks target known problems and negative controls. They measure regression coverage only. Four engine requests gained a top-three result and four lost one. The losses were item.set, nets, vcs.history_restore and zone.duplicate. All four landed fourth or fifth. The attached evidence lists the first five results for each changed request.

## What changed

- **Library and design.** One lib.resolve request can ask for pins and up to five footprint candidates filtered by the symbol. The caller still chooses the physical package. An optional picture shows a new symbol and footprint together before saving. Finding power symbols distinguishes power flags, labels and ordinary components.
- **Board editing.** board.pour uses the board outline and refills the requested layers in one undoable edit. It refuses invalid layers and duplicate pours. tryLabels tries ordered alternatives for up to eight labels, rolls back the group if any fails and charges the work actually tried. It can accept a distant label despite pre-existing silk warnings on the same pairs of objects. A new collision still fails. It does not backtrack across accepted choices.
- **Review and recovery.** inspect summarizes route lengths by layer and net, vias and suspect segments. A schematic-only edit can preview the correct document even when a save is held. Electrical findings no longer suggest a local PCB check. A pending rule approval takes priority over unrelated warnings. An out-of-range query page retains short sibling arrays.
- **Setup and discovery.** The setup snapshot includes constraints and layers. Search distinguishes questions from changes, recognizes Git operations and returns runnable job.run examples. All 11 supported export plans produced nonempty files from the returned arguments. This proves invocation and output creation. It does not establish manufacturing equivalence. STEP is board-only.
- **Saving and fabrication.** The plugin CLI checks design saves by default. The old --if-clean flag still works. The guarded path refused a new short and left the design untouched. Other files a plugin emits are separate effects. Fabrication checks can follow a single keyed delivery from its parent folder and accept absolute paths inside the project. They reject ambiguous folders, paths outside the project and tampered packages.

## Verification

On the Mac, 259 focused tests passed. These comprised 25 engine tests, 95 AX tests, 35 CLI unit tests, 93 plugin tests, one CLI save regression and ten CLI fabrication checks. The 29-call replay produced its four expected refusals. The declarations from the running server passed strict TypeScript checking. The token replay and proof scripts, agent-text, comments, file-size and git diff --check passed. Startup took 3,785 tool-list bytes and 869 instruction bytes. Cargo was used with the user’s approval after Blaze failed on an Apple Silicon JPEG instruction.

## Reproduce

Run from the repository with KELVIN_OFFLINE=1, the stock KiCad library path and KELVIN_REF pointing at a copy of the reference tree. Use a fresh scratch directory for each run. K is the absolute path to the compiled Kelvin binary. A is docs/audit/2026-12-16.

```sh
python3 -B "$A/journey_replay.py" "$K" "$OUT/actions" --check
python3 -B "$A/journey_exports.py" "$K" "$OUT/exports" --check
python3 -B "$A/script_search.py" --kelvin "$K" --json "$OUT/search.json"
python3 -IB "$A/opus-journeys/findings.py" "$K" "$OUT/findings" label_identity hint_direction deliver_folder
python3 -IB "$A/opus-journeys/journeys.py" "$K" "$OUT/lamp" design
```

For the five-call variant of the lamp, keep the design, explicit package choice, approval and delivery check identical. In the initial resolve list replace the bare switch ID with `{symbol:"Switch:SW_Push",footprint_query:"SW_Push 6x6"}`. Perform the second lookup only if the result lacks `Button_Switch_SMD:SW_Push_1TS009xxxx-xxxx-xxxx_6x6x5mm`. The five-call run returned that ID, persisted and delivered. Preflight found zero DRC errors, zero unconnected items, three warnings and zero ERC errors. The later compact folder inspection left three checks unverified, including the zip.

For the current guide on the same lamp, leave retry at its default, let tidy_silkscreen consider all references and replace the two manual zone calls with `kelvin.board.pour({net:"GND", layers:["F.Cu"]})`. This run used five calls and 9,151 reply bytes. The first save was held for review. After approval the package was delivered with zero DRC errors, open connections, DRC warnings or ERC errors. The independent compact folder inspection still left three checks unverified.

## Limits and remaining work

1. Search still misses 250 of 677 desired operations in the first three. Test competing intents and ambiguous names on fresh wording before changing more rankings. Keep library lookups distinct from placed items.
2. Moving a part can leave old zone fills in a check. Compare both states and report incomplete refill. A synthetic orphan teardrop disappeared on refill in our probe and Undo restored it. Check real teardrop designs before broadening automation.
3. Scripted rule edits can require a second approval. Keep approval tied to the reviewed change. A combined save and arbitrary export also needs sequencing. Neither should silently save partial work.
4. Reopening one scratch project after an edit and Undo offered recovery. Check that case and mixed board and schematic previews. Test attached sessions, full and legacy MCP, Python with real kipy, isolated libraries, live IPC and Windows separately.
5. Compare unseen, matched tasks by family. Grade artifacts first, then count responses, failed attempts, cache reads, fresh inputs, outputs, cost and elapsed time. Include the cost of looking up the right tool. A lower call count on one scripted path cannot establish a model-wide improvement.
