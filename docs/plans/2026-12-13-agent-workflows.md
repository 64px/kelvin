# How Kelvin can beat KiCad on agent work

13 December 2026 · Engineering proposal for Kelvin 0.2.0 at `12f238116` · Independent reviews by Neon and Opus 5.5 High

The findings below describe the original build. See the [release decision and candidate requirements](2026-12-14-ship.md) for what has changed and how to verify it.

**Make a correct, saved design take fewer decisions from the model.** Today even a successful Kelvin run makes the agent assemble the workflow, translate between incompatible reads and writes, and decide which checks it can trust. A faster individual tool call leaves all three costs in place.

Start with a complete example, exact command help and a reliable project setup. In parallel, fix verification and the grader. Then remove the repeated work between placement and a checked export. Keep the same electrical protections throughout. An agent that gives up, weakens a rule or silently exports an old design has lost, however few tokens it used.

## What failed on the new Mac build

I ran the bundled ARM64 CLI through real MCP sessions with a temporary home and disposable projects. These tests used no model calls. The existing [offline suite](../audit/2026-12-12/replay.py) passed 17/17. It covers recovery, preview, pagination, damaged ZIP rejection and synthetic claim validation. The following additional cases expose gaps outside that suite.

**Release blocker for unattended edits.** On a fresh StickHub copy, moving U1 by 1 mm and asking to save raised a new-error refusal. The board bytes stayed intact. A subsequent save with `verify: "none"` wrote the board. A fresh process reopened it and reported 404 errors including 77 shorts and 39 unconnected items, up from zero. The same quick check showed 404 immediately before and after writing. Automatic verification reported 518 in its own view. The count difference merits a separate scope comparison. The bad edit survived either way.

The [current contract](../../crates/cli/src/surface.rs#L18) explicitly allows this. The [save path](../../crates/ax/src/do_tool.rs#L430) skips its checks when verification is off. Two real transcript calls, K10/11 and K14/17, persisted with that setting. This does not show their boards had the injected fault. Limit opt-out to in-memory drafts. Every normal agent write should check its own revision. Give incomplete designs a separate recovery path. Repeating the StickHub sequence must leave the original file unchanged even after reopening.

**Release blocker for fabrication claims.** On a PIC programmer copy I changed schematic R1 from 10K to 999k without updating the PCB or saving. The live verification added a `footprint_symbol_mismatch` warning for R1. The plain fabrication BOM contained 999k. The on-disk schematic did not. Preflight still said ready and zero parity mismatches, exactly as it had before the edit. The control already had warnings. The defect is the missing new mismatch, independent of whether warnings should block export. Bind preflight and every exported file to the same snapshot before relying on this result.

| Fresh reproduction | Actual result |
|---|---|
| Create at the dot path in an empty folder | Refused but left three hidden files, including `.kicad_pro`. |
| Create at `node` and `node.kicad_pro` in separate empty folders | Identical three-name replies. Only the first nested the files under `node/`. |
| Look up the exact build and field-edit commands | Build answer ended inside the net list. Field answer omitted the row contract. Script help contained more detail. |
| Dry-run stock ESP32-WROOM-32E ground | `U1.1` failed as missing while Kelvin requested `U1.[1,15,38,39]`. Using the whole group succeeded. |
| Run the [published build example](../../crates/plugins/kelvin.d.ts#L395) in a fresh profile | Six parts, five component footprints and SW1 unresolved. ERC found five footprint link and 15 symbol library warnings. The suggested first picture targeted a mounting hole warning ahead of eight opens. Routing had not yet run. |
| Request layer data, text or a part by name | `board_layers.get` suggested writes. A text-kind search and `properties("R1")` failed. A part lookup followed by the field-table query using its ID worked. |
| Ask to wait 600 seconds | Refused. The listed tool schema gave no numeric maximum. |

**For testing this build now**, use copies. Keep verification enabled, inspect rule changes and reopen the saved files. Independently check the final netlist, board, BOM and fabrication outputs before ordering. No product fix in this proposal is included in the local build.

## What we know

The [transcript review](../progress/agent-efficiency-2026-12-13.md) gives each pair, the unmatched jobs and the raw-score reconciliation. The stopped Windows run used Sonnet 5.5, Kelvin `b59a32e3c` and KiCad 10.0.8. Only eight design pairs match, with seven distinct specifications. The 31 scores include no paired routing or review comparison. This is development evidence. No speed or general superiority claim follows.

| Eight matched designs | Kelvin | KiCad with guide | What matters |
|---|---:|---:|---|
| Original strict passes | 6 | 8 | Two Kelvin projects landed one folder too deep |
| Passed after grading from the actual root | 8 | 8 | Diagnostic only. Two Kelvin designs still had DRC warnings |
| Recorded spend | $7.6697 | $5.4043 | Kelvin cost 42% more and won on price once |
| Cost per original pass, including failed attempts | $1.28 | $0.68 | Even forgiving folder placement gives $0.96 for Kelvin |
| Model responses with usage | 370 | 131 | 46.25 versus 16.38 per job |
| Tool requests | 534 | 147 | A shell request can run an entire program |
| Mean tool text per request | 1,590 bytes | 1,616 bytes | Individual replies are similar in size |
| Generated tokens | 246,627 | 271,316 | Kelvin saved 9% here |
| Cached tokens read | 22.13 million | 5.51 million | History got longer and was read many more times |

**Why we missed it.** [A5](2026-12-09-release/done/A5.md) measured startup. [A9b](2026-12-09-release/done/A9b.md) deferred new placement operations until there were traces. [The additional work](../progress/build-1212.md) fixed real issues in selection, counts, latency and fabrication. None of those checks showed how often a model had to stop and ask another question. I treated component results as stronger evidence of end-to-end performance than they were.

### Three findings that change the priorities

1. **We actively discourage the guide.** The earlier account missed the [installer](../../xtask/src/bench_ax/agent.rs#L110). I checked the first system event of each design transcript. All 16 Kelvin sessions offered the Kelvin skill, zero invoked it. All eight KiCad sessions offered and invoked theirs. Kelvin’s [description](../../crates/ax/src/ax/shell.rs#L431) tells connected agents “do not load this.” Its contents focus on shell use. The [KiCad walkthrough](../../xtask/src/bench_agent/arms/kicad-skill/SKILL.md) teaches a sequence. Seven KiCad sessions wrote an A* function. The comparator was a model writing and rerunning programs with a guide. The contribution of guidance alone is unknown.
2. **Fixing errors alone cannot close this gap.** Grouping requests by response within each matched trace gives 47 responses doing only searches, 31 doing only flagged failures and four mixing the two. Those 82 read 4.74 million cached tokens. Simply subtracting them leaves 288 responses. Even 230 responses contained neither a search nor a flagged failure, compared with 124 for KiCad. Already 149 Kelvin responses issued multiple requests. We need to remove dependencies between consecutive calls. These counts describe the recorded path, not a prediction of how an agent will behave after a fix.
3. **Finishing is where repetition costs the most.** From the first routing script onward the model read 76% of cached tokens, including layout, labels, zone fills and exports. Extra reads cost about $1.66 and cache writes $0.85, offset by about $0.25 in output savings. More useful detail at the right moment can save money. Cutting every answer shorter caused some of the failures.

### What a good run should feel like

For a four-layer sensor node, the agent should be able to take these steps using stock Kelvin, with no raw file repair. These are intended outcomes. The code does not yet deliver all of them.

| Stage | What the agent supplies | What Kelvin returns before the next decision |
|---|---|---|
| Prepare | Name, destination, dimensions, stack, requirements | Exact future paths, library sources, incompatible or missing parts, no writes on refusal |
| Resolve | Parts, rails, pin assignments, no-connect intent | A complete list of ambiguities and missing pins, with usable replacement values |
| Build | Validated design and mechanical constraints | One reversible schematic and PCB change, dimensions, unplaced parts and conflicts |
| Inspect | Questions about signal flow, clearance or fit | Coordinates, references, violated rules and a crop only if geometry needs a picture |
| Route | Protected items, priorities and time budget | Checked progress, outstanding nets with reasons, time left and a safe continuation |
| Finish | Zone, marking and assembly policy | One proposed set of edits with a preview and an exact rollback |
| Verify | Intended revision, required checks | Current ERC, DRC, opens, parity, fill, warnings and rule changes, each with scope |
| Deliver | Explicit save and export destination | Reopened project, checked files, assembly exclusions, outstanding issues and revision |

The agent still chooses the circuit and placement trade-offs. Kelvin should handle the deterministic translations, checks and file bookkeeping. Every stage must also work on an existing project without regenerating unrelated work.

## Build order and acceptance tests

The first three workstreams can proceed independently. Each should start with a failing offline reproduction. Test a deliberate break and restore it. Keep the lower-level API available for uncommon work. Extend the [offline replay](../audit/2026-12-12/replay.py) so every regression can be checked without buying another model run.

### 1. Make the first answer executable · AX, CLI and plugins

**Give the agent a working path.** Keep the four main MCP tools. Replace the instruction discouraging help with a link to a short, task-specific example available through both MCP and the installed skill. Show the literal project filename, stock lookup, pin mapping, placement, zone, timed route, checks, explicit save and export. Include variants for editing an existing project and for reviewing without writing. Generate the examples from tested scripts. Run them on unrelated projects in a clean user profile. No corpus-specific names, dimensions or answers in product instructions.

**Separate browsing from exact help.** All 19 exact `kelvin.build` lookups across the 16 designs stopped in the same unfinished example. In K04 a user asking for the exact field edit received “An array with one object for each field, in order.” Six consecutive failed attempts followed. The [search formatter](../../crates/ax/src/ax/mod.rs#L448) trims descriptions, argument details and optional fields. [Script help](../../crates/plugins/src/host.rs#L748) has more information. Supply one authoritative exact entry with required keys, nesting, valid enums, units, a paired read and a runnable example. Never cut a JSON example in half. Keep broad results ranked and short. Show recipes in detailed searches too. A stronger match should explain why it won. If falling back to partial matches, label them.

**Make reads usable for edits.** In K02, K05 and K13, the agent guessed the same drill-setting interface. A `min_via_drill_mm` read becomes `min_through_hole_diameter` in nanometres. Provide a supported read/edit translation for constraints, stackups, net classes, zones, fields and layers. Keep the engine’s integer units. Convert once at the script boundary, reject mixed units and show the actual resolved value. An invalid query should suggest reads. Resolve a reference or handle consistently, require disambiguation for repeated sheets and reject stale object IDs. Give text items an explicit lookup path. Return all independent validation errors at once, including the path to each bad field.

**Pass when** the K04 edit takes one lookup and at most two script calls, K02’s four-layer setup round-trips without reading raw files, and a no-op write of each supported read preserves values and units. Missing width, visibility and italic must produce a single complete refusal and no mutation. Test every published example through the actual client. The harness should count handled script failures separately from failed requests.

### 2. Make projects portable from the first write · engine and build helper

- Validate the destination before opening or writing anything. Show the working-directory-relative paths in the preview and result. Preserve the documented folder form. Use `node.kicad_pro` for a project in the current folder. Test dot, empty, parent, occupied, nested and read-only paths on a scratch copy. Refusals must leave the entire directory unchanged. Specify exact filenames in both benchmark prompts.
- Resolve stock and custom libraries once. [Library lookup](../../crates/engine/src/library/manager.rs#L103), [configured tables](../../crates/engine/src/library/tables.rs#L91) and [the grader](../../xtask/src/bench_agent/grade.rs#L28) can see different sources. All 16 Kelvin designs used shell commands around library tables. Log which source each process resolved, with paths redacted. Reproduce with no user tables, a custom override, a missing custom symbol and a shadowed stock name. Preserve KiCad’s warnings for genuine missing resources. Where portability requires project-local entries, propose only the necessary rows and preserve overrides. Never rewrite global configuration.
- Six first build attempts returned specification problems. Four involved stacked ESP32 pin numbers. The [resolver](../../crates/plugins/src/build.js#L134) compares whole strings. Resolve a physical pin such as `1` against its logical group `[1,15,38,39]` using the symbol model. Reject conflicting net assignments and ambiguous aliases before mutation. Never tie pins purely because their names match. Include a custom Nano and a multi-unit part as controls.

**Pass when** every scratch project reopens from a second directory with the same pin-to-net assignments in Kelvin and KiCad. The stock-only cases need zero manual table edits. The intentionally missing custom part must still fail. A bad build must leave no partial board and must not look like success merely because JavaScript caught an exception.

### 3. Give checks, saves and exports one revision · engine, AX and fabrication

**A clean quick check cannot certify a package.** [Script DRC](../../crates/plugins/src/reads.rs#L302), automatic verification, [fabrication preflight](../../crates/plugins/src/export/fab.rs#L202) and the independent grader have different scopes. In particular, the plain export can use an unsaved schematic for its BOM while parity can load the neighbouring schematic from disk through [DrcInput](../../crates/engine/src/core/checks.rs#L378). Reproduce with a value change and a net change, with and without refill. A saved baseline and the unsaved edit must have distinguishable results. If live parity cannot run, state exactly which comparison is missing and withhold readiness.

Return a compact record of the design revision, saved revision, affected files, rule changes, fill freshness, ERC, DRC, open connections and schematic parity. Include absolute counts and separate changes since the previous edit from changes since disk. Show blocking errors before warnings. Make the next suggested view point at an actionable error. Keep all findings available by handle. Only reuse a check when inputs, rules, libraries, fill and scope still match. Preserve the mandatory full save check. Of 28 matched requests asking to save, 19 supplied rules acceptance. That alone says nothing about whether a change was appropriate. Show the exact rule diff and refuse unexpected changes.

**Fabrication needs its own proof.** K07 filtered mounting holes out of placement data in the shell. Offer explicit assembly and raw KiCad output policies. Reconcile the BOM and placement lists with the populated variant, mechanical holes, DNP flags, intentional exclusions, through-hole parts, both sides and origin. Preserve raw KiCad behaviour. Check actual Gerber content, outline, required copper layers, plated and non-plated holes, drill units and alignment against the same design. Extend the [ZIP verification](../../crates/plugins/src/export/fab_check.rs) to the benchmark’s plain folder. Reject blank, stale, missing, duplicated and shifted layers. Stage changes privately. Simulate failure halfway through publishing and prove the prior package survives.

**Pass when** changing one open schematic produces a matching BOM and an accurate mismatch report against the board. A missing check can never appear as a zero. Reopen the saved project in another process and independently verify the exported revision. Inject a board error, an ERC-only error, a missing link, an ignored warning and an edited rule. Each must appear in the correct category. A script must never win by disabling verification.

### 4. Stop redoing successful work · AX, layout and UI

The biggest opportunity after fixing discovery is to let a single script complete a sequence without a model turn between deterministic operations. There were 313 matched `do` requests. Scripts already used batching. The missing piece is a dependable way to pass the output of one step into the next.

| Workflow | Evidence of friction | Change and test |
|---|---|---|
| Place and constrain | K02 excluded two parts from its outline. K05 moved parts and rerouted. | A placement preview should return body and courtyard bounds, edge and antenna constraints, unplaced references, overlaps and a proposed correction. Try two placements from the same baseline, accept one and undo exactly. Keep intentional overhangs explicit. |
| Route and pour | K03 submitted 18 scripts naming zone fill and 11 naming autoroute. These are mentions, not execution counts. | Return the affected nets and stale fills. Let one script make a bounded repair and refill once where valid. Compare with full refill on the same revision. Preserve protected copper, clearances and plane connectivity. |
| Clean up text | K04 spent 12 scripts on field editing. K09 retained three warnings. | Support a field patch by reference, side and property. Preserve unrelated values and mandatory fields. Preview label moves against pads, mask, board edges, other graphics and locked artwork. Show unfixable items. Never hide labels to improve a score. |
| Inspect a change | 55 matched Kelvin renders, 40 between the first route and fabrication. | Return the affected rectangle, side, layer, revision and stable object handles. Offer a marked crop or before/after view. Keep full board inspection available. Reproduce bottom-side and mirrored coordinates and request a second view after an edit. |
| Return results | K05 call 19 returned 16 KB. Some scripts return the route that Kelvin also reports separately. | Keep one routing summary, one set of current counts and a link to full detail. Preserve explicitly requested raw data. Test a paged reply, a repeated edit that adds nothing and a revision that invalidates a prior page. |

**Pass when** the above operations fit in a tested script per user decision, with no hidden edits and no raw board parsing. Count actual model responses separately from engine operations. Delay a new general placement language until the examples demonstrate a missing primitive.

### 5. Finish or recover a route · router, jobs and document history

K17 and K18 reached the 1,800-second limit on StickHub. Intermediate requests reported 58/96 and 84/110. Neither requested a save. The graded files still had 128 and 113 opens. These are different scopes. There is no evidence that a fully clean result ever existed or that the save guard alone caused either timeout.

1. Publish [the actual bounds](../../crates/ax/src/do_tool/long.rs#L5) for polling and execution. Distinguish waiting for a reply, the router’s own time limit and the session deadline. One validator must serve every entry point. Replace the [obsolete cancellation guidance](../ax/mcp.md). Report remaining budget where supplied by the host. An unknown budget must say so.
2. Return board-wide opens before and after, attempted subset, reason codes, fully checked candidate, changed protected items and suggested next operation. A preview ID, running job and saved revision must be unambiguous. Reject a continuation against a changed design.
3. Make existing checkpoints and retry keys discoverable. None of the 313 matched script requests explicitly used either. Preserve the best verified candidate separately from the working design. A recoverable draft can be incomplete. Label it with the exact unresolved work. Never silently save it over the user’s files or call it finished. An explicit discard must discard it.
4. Reserve time for refill, parity, DRC, save and reopening. Measure that reserve on each board size. A repeat with the same blockers and no improvement should offer a different local repair or stop. Prevent repeated full-board retries by default.
5. Replay both StickHub starts with early stop, stop during verification, process loss, cancellation, resumed work, rejected save and exact Undo. Compare with PIC and Sonde, a constrained bus and a protected existing board. Require no new errors or opens on a claimed completion, unchanged protected copper, unchanged rules and truthful partial counts. Measure vias, length, skew, detours and removed copper alongside runtime. A new error remains a blocker even when the completion count improves.

The [router record](../progress/router-integration.md) contains real small-board successes and misses on dense boards and repairs. The benchmark contains no paired route result. Neither is evidence Kelvin routes better than KiCad plus an agent’s own scripts.

### 6. Cover the workflows the eight designs missed

These are proposed regression cases, not claims that every subsystem failed. Each case needs both a normal result and a refusal or recovery. Run from the CLI and MCP where supported, then through the attached app where state or approval matters.

| Area | Exercise | Required proof |
|---|---|---|
| Existing projects and review | Review one clean board and one with injected and natural issues. Identify a repeated sheet, a back-side item and a rule exception. | No design edits. Each finding cites a location, rule, object and evidence. Deduplicate related markers. Label uncertainty and distinguish “unchecked” from “clean”. |
| Schematic and libraries | Replace one part, reannotate, preserve pin swaps, sync the PCB and reopen with an unavailable library. | Stable logical connectivity, explicit unmatched pads, no lost custom data and an actionable recovery path. |
| Change requests | Move a connector and its decoupling, update a repeated channel and repair only affected tracks. | Requested geometry, preserved unrelated items and paths, a small human-readable diff and exact Undo. Check intent separately from DRC. |
| In-app agents | Select a part, ask for a local change, revise the board while approval is visible, then reconnect to a different project with the same name. | Bind the request to document identity, selected IDs and revision. Stale approval and retries must write nothing. Surface new risks, saved state and Undo scope in the same view. |
| Permissions and recovery | Downgrade permission while a job is running, interrupt a save and retry the same request after an external modification. | Recheck before committing. No bypass by script, shell plugin or attachment. Preserve the newer file. A duplicate key cannot apply a change twice. |
| Simulation | Run a known circuit, then remove a model, corrupt a pin mapping and cancel a long analysis. | Compare units and numerical outputs with an independent tolerance. Report missing models and stale results. Never infer electrical function from DRC alone. |
| Fabrication and handoff | Change the population variant, inspect both sides and re-export after editing the board. | Verify actual artwork and references, source revision and file hashes. Detect stale outputs even if every filename is present. |
| Large boards and visual UX | Ask which items violate a selected rule, follow a result to the canvas, resize and inspect the edit on both sides. | Stable paging, useful first result, no unexplained selection change, no obscured approval. Check mouse, keyboard, zoom and recovery in a real window. |

Retain the existing [retry and recovery tests](../progress/build-14.md), [proposal safeguards](../progress/build-15.md) and [daily workflows](../progress/build-20.md). They are starting coverage. The [release record](../progress/release-checks.md) still lists unexplained Windows capture failures and independent comparison differences. Do not equate a later green capture sweep with a diagnosed crash or claim universal KiCad interchangeability.

## MacBook build and interface findings

The local build uses the same app, engine and benchmark source as the stopped run. After Blaze rejected an ARM JPEG instruction, the owner approved locked Cargo for this build. The ARM64 0.2.0 app is installed separately as `~/Applications/Kelvin 0.2.0.app`. The older system copy remains. An initial package check detected the developer’s home path in an autoroute scene. Rebuilding with a checkout-relative fixture path and stripping debug paths removed it. No product source changed.

The local signature and package checks passed, including two demo boards, symbol and footprint discovery, bundled ngspice and a simulation. No full 3D model library, blocks or optional color folder was bundled. The Windows BOM script and publication archive checks did not run. This local build is ad hoc signed. It has no notarization or public distribution approval. Compiler warnings include conflicting Unix declarations of `localtime_r`. Check the import logging code against the platform type before release.

I inspected nine headless images. The agent examples are staged UI states, not new model sessions.

| Images | Verdict and next check |
|---|---|
| `wizard.png`, `board.png` | Setup and the PIC board rendered with their controls visible. The setup scene contains sample settings. The board rendered byte-identically after removing the build directory. |
| `schematic.png`, `solo.png`, `sheet.png` | Passing the schematic filename beside the board produced the same PNG as opening the project in the headless path. The standalone sheet and explicit schematic view rendered correctly. Test whether opening a schematic in Finder selects the requested document. |
| `agent.png`, `narrow.png` | At 960×640 the approval card and command panel obscure much of the design. The card shows 51 new issues, with only two full rows visible at once. The stale state offers Dismiss but retains a move annotation for the deleted part. Keep the affected geometry visible, offer a focused before/after view and hide obsolete annotations. Test the last row and keyboard actions live. |
| `route.png`, `checks.png` | The preview distinguishes Keep from Discard. The checks panel reports 41 footprint-library warnings in the isolated profile. Some narrow list text is clipped and a toast covers board detail. Confirm navigation, zoom-to-item and the library fix with a fresh profile. |

The images do not establish input latency, keyboard focus, window restoration, accessibility or crash freedom. Try the bundled PIC demo first. Select the schematic tab, inspect its second sheet, change one component on a copy, compare the board, undo and reopen. Use a second copy for any agent experiment.

## How we decide whether it worked

### Repair the measurement first

Keep the original run and scores immutable. Version the new grader and run both versions on retained artifacts when available. The new checks belong on both sides.

- [Design grading](../../xtask/src/bench_agent/grade.rs#L209) accepts the fabrication component with four three-character extensions beginning with g, one drill file and two CSVs. That proves presence only. Require meaningful files matching the final saved design. Check actual ground connectivity and the antenna exclusion where requested. A missing ground pour, wrong variant, renamed empty file or pre-edit export must fail independently.
- [Route grading](../../xtask/src/bench_agent/grade.rs#L273) records some quality measures without deciding whether the trade was acceptable. Compare protected objects, connectivity, rule settings, fills, length, vias, differential constraints and original copper retained. Report incomplete attempts separately. Avoid converting an arbitrary speed target into a reason to accept weaker electrical results.
- [Review grading](../../xtask/src/bench_agent/grade.rs#L315) currently accepts half the injections found. The three completed Kelvin reviews passed with recorded precision of 83%, 33% and 24%. Validate flag locations and severity, merge duplicates, and adjudicate plausible natural defects before counting false positives. Score both precision and recall, plus unsupported claims on intentionally clean boards. Require unchanged inputs.
- Record declared outputs, active library sources, installed and invoked guide, commit, model, tool versions and rejection reasons. Separate script-caught failures, blocked unsafe changes, missing replies and timeouts. Keep redacted, ordered event records for successes too. Strip project contents, secrets and absolute user paths before sharing. Include PDF blocks in byte accounting. Use recorded usage for cost, report estimates separately and never present bytes as tokens.
- Compare shipped defaults against shipped defaults, including useful guides on both sides. Run a separate guide-off control only to isolate cause. Match tasks, repeat counts, budget, machine, permissions, stock libraries and grading. Alternate run order. Measure latency without overlapping jobs. Count total spend across all attempts divided by verified completions. A timeout contributes its cost and no completion. Publish paired outcomes, including regressions and workarounds.

### Proposed gates, in order

| Stage | Do this | Advance only when |
|---|---|---|
| A · Offline | Turn the observed errors into independent fixtures. Run exact help, stacked pins, dot path, libraries, verification, recovery, export and the existing replay suite. | Every positive case passes. Each deliberately broken counterpart fails for the expected reason. No unrequested writes, rule relaxation or stale approval. |
| B · Offline | Run the complete examples through a fresh installed client, then perturb the part, layer count, project path, board side, project state and budget. Use independent KiCad checks on scratch copies. | No handcrafted table or design-file repair on stock examples. Verified revision equals saved and exported revision. Publish every unresolved discrepancy. |
| C · Small paid diagnostic, only with fresh approval | Use fresh matched tasks spanning design, change, route and review. Freeze prompts and the stopping rule first. Compare the active guide with the old path on development tasks if the budget allows. | Target at most 20 model responses per small design on average, no repeated schema error after exact help, no lost work on timeout, and no quality regression. Stop spending if the mechanism fails. |
| D · Independent comparison, separately authorized | Use unseen generated or sealed tasks across at least three families. Report by family and against the strongest working baseline. Never tune on these tasks. | Meet the [existing statistical claim rule](../ax/bench-agent.md#the-claim) and the stronger internal goals below before promoting an advantage. |

**Proposed product target.** At least 25% lower spend per verified success, with no observed drop in completion rate or warning-free output, no protected edits, and fewer model responses. For review, target at least 90% precision and 90% recall on adjudicated issues and no missed critical injections. Report uncertainty and actual denominators. These are proposed engineering goals, not existing release rules.

At the old baseline, eight passes would need to cost at most **$4.05 total**, down about 47% from $7.67. That is a sizing calculation, not a forecast. Merely matching KiCad’s response count could still leave bigger histories or weaker results. Measure the whole task.

The predeclared publication rule requires at least 12 unseen pairs in each of at least three eligible families and an exact non-inferiority test with a 10 percentage point margin and p below 0.05. “Cheaper” and “fewer calls” each require their own upper 90% bootstrap bound below one. Thirty-six pairs is a floor, not a guarantee. Eight pairs cannot substantiate either claim. A second model and an independent operator should reproduce the improvement before generalizing beyond the named configuration.

### What to do first and what to leave alone

1. Start the offline regression fixtures, the exact-help and project fixes, and the same-revision fabrication checks together. Treat a false readiness result or a write after refusal as higher priority than cost.
2. Land the runnable workflow only after those contracts work. Compress repeated successful actions next. Use retained trace patterns to choose what to automate, without encoding benchmark answers.
3. Test recovery and board quality before attempting more router speed work. Keep the current electrical and approval protections. Do not remove safety checks, hide warnings, silently accept changed rules or delete detail needed to debug a failure.
4. Use the offline evidence to decide whether a new paid pilot is justified. The previous comparison remains stopped. No public performance copy should use the diagnostic regrade as the original result.
