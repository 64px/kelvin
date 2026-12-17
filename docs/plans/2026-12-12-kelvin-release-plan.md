# Kelvin release plan · 12 December 2026

A designer opens a real KiCad project, finds one problem, fixes it alone or with an agent, and can prove exactly what changed, what passed and what reached disk. Make that whole trip fast enough to repeat all day.

Keep the 0.2.0 teams moving. Add the missing cases below to their proof lists. Hold public release until the file, query and review blockers are clear on one candidate. Hold fabrication readiness and comparative agent claims until their own evidence exists. Ship a narrow, accurate claim when a capability still has limits.

[Audit and reproduction details](../audit/2026-12-12/README.md) · [Offline replay](../audit/2026-12-12/replay.py) · [Live execution log](../progress/release-exec.md) · [Existing packages](2026-12-09-release/README.md)

**Three routing requirements now have [reproductions and acceptance tests](../audit/2026-12-12/routing.md).** Stop a drag at the legal boundary, move all selected vias as one unit, and show when a nearby capacitor takes a long copper path to reach its pin. These belong in the release decision alongside recovery and safe agent edits.

[Scope](#what-is-already-covered) · [Immediate fixes](#1-fix-the-decisions-that-can-lose-work) · [Designer workflow](#2-make-one-workflow-exceptional) · [Agent efficiency](#3-reduce-agent-work-per-correct-outcome) · [Performance](#4-make-interaction-speed-a-release-property) · [Release gates](#5-decide-what-ships)

## What is already covered

The [release scope](2026-12-09-release/README.md#order) contains 165 of the original 175 packages. Ten are deferred, including W5D and later routing stages. At `0fbda8bb9` the [register](../progress/release-exec.md#packages-165) marked **102 merged, 36 assigned to lanes, 25 todo, one partial and one awaiting evidence**. All 102 have records. U1f landed separately. The count measures integration, not release confidence. A lane assignment can cover several packages. O2b, U2f and U3 changes have been handed to their leads for verification. U4c2, U4c3, U4h and U4i are now assigned.

| Existing work | Merged | Leave with the current owners | Add to their verification |
| --- | ---: | --- | --- |
| S-1, S-2 · files, commands, extensions | 19/19 | Existing save guards, crash handling, plugin and IPC work | Restore collisions, stale consent, unavailable history, reopen after failures |
| W · workspace | 11/13 | W5B and W5C, split and project memory | A long board-sync diff with the inspector open, then switch project and return |
| T-C · tools and board setup | 14/18 | C2, C4, C5 and T4a. T4a needs O2a. | Recheck edited rules, changed connectivity, silkscreen and export after undo |
| U-1 · dialogs | 10/11 | U1d and the additional U1f changes | Focus return, busy close, rejected input and recovery |
| U-2 · controls and window sizes | 4/16 | U2, U3 and U5. U5 code handed off at `9b4b6cb7a`. | Finish the 18 pairs and 240 images in its record. Add the specific small-window decision cases below. |
| U-3 · editor screens | 2/18 | U4 series, including routing, schematic, symbols, footprints, setup, 3D, Gerber and simulator | Prove a useful outcome in each editor, including the U4b fit regression case |
| O-L · first use and release | 3/10 | O2a part one landed. O2b, O3, L2 and L3 remain. O3a still owes Suggested and ledger work. | Link onboarding to a first successful check, validate scene fixtures and reconcile release gates |
| A-1 · benchmark and review | 4/6 | A9d families. A9b waits for traces. | Prove the comparison inputs and grade failures before paying for runs |
| A-2 · agent commands | 15/15 | Keep four default tools, code mode and result budgets | Reopen the failing paths for preview, paging, retry, save status, renders and fabrication |
| A-3 · app agent | 9/10 | A7d modes, plain-language status, history and Undo run | Put consequences beside approval, show permissions and stop stale decisions |
| R-1, R-2 · routing | 11/29 | Existing correctness, repair, inference, quality, controls and cancellation work | Keep batch 5 held. Use independent labels, compare retained copper with KiCad and time Stop. |

This adds acceptance cases to existing packages. It does not start a replacement backlog, change assignments or mark work complete. Treat the [earlier inventory](../audit/2026-12-09/known-open.md) and [command coverage](2026-12-09-release/AG0-agent-coverage.md) as leads. Reproduce on the integrated build before reopening a historical report.

## 1. Fix the decisions that can lose work

**Architecture.** Use the existing Rust engine for document identity, revision, history, undo and checks. Keep one command result in `kelvin-ax`. Adapt it to the local MCP server, attached session, CLI and Rune inspector. Let wgpu draw the same affected objects. Keep JS paging and declared types aligned with the engine. Use xtask for independent evidence. Keep KiCad as a test oracle. Preserve KiCad file bytes and ordering, and record any required safety deviation through the existing review process.

Run these five work streams concurrently when the current owners have capacity. Within each stream, first see the failure on the exact build. Add the smallest durable regression at the public boundary. Make it fail by breaking the guard, restore the guard and rerun. Keep before and after evidence together.

### 1A · S1b and A4b own recovery

- [ ] Reproduce `restore-control`, `restore-collision` and `restore-stale` in the [replay](../audit/2026-12-12/replay.py). Fix [local history](../../crates/engine/src/vcs/local_history.rs#L402) before changing either caller. Reserve private staging paths, stop on unowned paths and preserve rollback material until success.
- [ ] In [recovery offers](../../crates/engine/src/vcs/recovery_offer.rs), [CLI recovery](../../crates/cli/src/recovery.rs) and [app autosave](../../crates/app/src/autosave.rs), bind confirmation to exact input versions. Surface newer files, unapplied changes and failed copies while work can still be saved.
- [ ] Accept only when the original draft restores, unrelated files survive, any external change forces a new decision and a failed restore still leaves a usable original or named backup. Verify the same behavior after EOF, crash, full disk and a second editor's save.

### 1B · A-2 owns the promise made by a call

- [ ] Validate the entire command before any project creation or file operation in [surface.rs](../../crates/cli/src/surface.rs#L183) and [the parser](../../crates/ax/src/do_tool/parse.rs). A preview may be rejected explicitly. Every rejected or previewed create leaves zero filesystem changes.
- [ ] Correct [JS find](../../crates/plugins/src/prelude.js#L224), [engine paging](../../crates/engine/src/ax/find.rs) where needed and [the declarations](../../crates/plugins/kelvin.d.ts). Require exact ordered membership of all 94 parts, all 63 C*/D* parts and both requested nets. Cover fields that omit the identity, duplicate or overlapping selectors, skipped pages and an edit between pages.
- [ ] In [do_tool](../../crates/ax/src/do_tool.rs), [retry storage](../../crates/ax/src/do_keys.rs) and [MCP](../../crates/cli/src/mcp.rs), distinguish an applied edit from a persisted one. Reject mismatched keys without mutations. A stale retry must report both revisions. Verify by reading disk in a fresh process and checking the current in-memory position.
- [ ] Test local and attached calls where each is supported. One retry must never move a part twice. A refused save must give the next safe action with a short cause the host can read directly.

### 1C · A7d, U5 and W5B own the review

- [ ] Put the change, side, units, check coverage, error delta and action in a shared reading order in [agent.rs](../../crates/app/src/shell/agent.rs), [ghost_diff.rs](../../crates/app/src/shell/ghost_diff.rs) and [the agent bar](../../crates/app/src/shell/agentbar/view.rs). Keep the graphics anchored to the changed objects. Let the inspector host the review when the card would cover evidence.
- [ ] Give pending, interrupted, stale, unavailable and failing checks their own visible states. A clean local check must say what area it covered. Disable stale approval in both keyboard and pointer paths. After rejection return focus to the original selection.
- [ ] Add `agent-ghost`, `agent-bar-waiting-stale`, `workspace-sync-split`, `sheet-markers-errors` and `footprint-viewer` to the targeted size pass wherever missing. Use [workspace sync](../../crates/app/src/shell/workspace/sync.rs), [checks](../../crates/app/src/shell/checks.rs) and [viewer fit](../../crates/app/src/footprint_viewer/mod.rs). The reference [images](../audit/2026-12-12/frames/) show the failure, never a golden target.
- [ ] Prove both pads, both footprint names, every action, the stale reason and all 51 new violations are discoverable without moving overlays. Exercise 960×600, 960×640, 1440×900 and a wide window, light and dark, 1× and 2×. Include a long identifier, larger UI text, keyboard traversal, visible focus, accessible names and a non-color cue. Resize through the breakpoints while a proposal is open.

### 1D · A-1 and O-L own evidence

- [ ] Fix [pair selection](../../xtask/src/bench_agent/stats.rs) and [the claim generator](../../xtask/src/bench_agent/claim.rs). Require the locked run manifest, compatible inputs, complete paired measures and unique sampling units. The clean control is accepted and all five misleading examples fail with a useful reason.
- [ ] Check the exact [fabrication archive](../../crates/engine/src/fab/bundle.rs) in [fab_check](../../crates/plugins/src/export/fab_check.rs) with A-2. In the meantime give the folder check a precise label and mark the archive unchecked. The README-only ZIP must never produce a successful archive verdict.
- [ ] Before the real campaign, reconcile G10 with the one-run rule in [EXECUTION](2026-12-09-release/EXECUTION.md#5-the-agent-benchmark-runs-once). Include the three real tasks in the approved run and retain the replay inputs. Leave schedules off. Seek cost approval only when the plan and estimated spend exist.

### 1E · Manual routing and layout review need separate proof

- [ ] **Engine and U4c2.** Reproduce the six [blocked-endpoint trials](../audit/2026-12-12/routing.md#1-a-trace-should-stop-at-the-obstacle-and-stay-where-the-designer-sees-it). Resolve to the nearest feasible boundary along the drag and commit the visible geometry. Pointer event frequency must not determine where copper lands.
- [ ] **Engine and U4c3.** Exercise [via groups](../audit/2026-12-12/routing.md#2-a-group-of-vias-should-move-as-one-selection) through both the editor and the command path. Refuse partial execution now. Enable group drag only when all selected vias, attached tracks and one-step undo work in either selection order.
- [ ] **R-2, R-1 and A-1.** Connect [pin-level route evidence](../audit/2026-12-12/routing.md#3-a-clean-rules-report-cannot-grade-the-layout) to Review, the agent result and the benchmark. Use the existing scorer and planned power and repair work. Demand the direct 4 mm route outrank the 24 mm detour for the stated reason. Retain a placement warning for the 14 mm control.
- [ ] Measure each attempt through successful drop, save and inspection. A designer should need one drag and no corrective click for either routing task. Track retries, undo, accidental partial moves and time spent identifying the limiting constraint.

**Exit for this phase.** Re-run the [published reproduction command](../audit/2026-12-12/README.md#release-evidence-and-repeatability) and the additional manual cases above. Keep all three positive controls. Close each failure with its replacement evidence. A narrowed contract needs a new independent expectation and a visible scope label. A failed assertion cannot be retired simply because an implementation changed.

## 2. Make one workflow exceptional

**Make the selected object the starting point for help.** A user should be able to keep a finger on a failing pin, inspect it, ask for a constrained fix and evaluate the result without describing the board twice. The same workflow should work without a model. This is the highest-value addition beyond the existing packages.

Use one script for the demonstration and the acceptance test. On a copy of a real project, introduce a known schematic pin problem and a footprint change. Preserve two unrelated edits as controls, including one made by the person during review.

| Step | What the designer sees | What the agent needs | Evidence of success |
| --- | --- | --- | --- |
| 1. Open | A recognizable board, saved revision and any missing libraries or newer files | Project identity, revision, capabilities, active editor | The board is selectable. No surprise setup or sign-in. |
| 2. Find | A check row says which pin, what failed and why. Choosing it centers the object and highlights its counterpart. | Stable finding and object IDs, side, sheet, units, rule and age | One action reaches the pin. Back returns to the prior view and list position. |
| 3. Scope | “Fix this pin” starts from that selection. The person can limit edits to the sheet or chosen parts. | Selection, permitted changes, locked objects and base revision | No copied IDs, project dump or repeated discovery. A read-only session can still explain. |
| 4. Compare | Old and proposed geometry, net change, nearby checks and any untested area appear together. | Small before/after data with affected IDs, verification scope and a link to the same crop | One gesture alternates before and after at fixed zoom. New failures stay visible. |
| 5. Decide | Reject, refine or apply. An intervening user change refreshes the comparison. | Revision check, explicit outcome, reason and one safe next action | No stale acceptance. The rejected version leaves no edits or files. |
| 6. Keep | Run history shows changed objects, new and resolved issues, what remains unsaved and what can be undone. | Actual saved revision, files and final check results | Undo run preserves the person's edit. Redo, save, reopen and compare in KiCad. |

Start in [checks](../../crates/app/src/shell/checks.rs), [workspace](../../crates/app/src/shell/workspace/mod.rs), [agent bar](../../crates/app/src/shell/agentbar/mod.rs), [attachment](../../crates/app/src/shell/attach.rs) and [picture selection](../../crates/ax/src/ax/picture.rs). Reuse existing finding handles, selection, changes, run history and project limits. Pass a small selection snapshot to the attached session, refresh on revision change, and fetch details only on demand. Keep the four MCP tools. Add a new verb only after repeated traces show a missing operation.

**Trust test.** Before accepting, can a designer point to the exact copper or pin that will change, name the new violations and say whether the edit will be on disk? Ask this before revealing the result. Count wrong predictions as design failures even when the edit itself succeeds.

### Daily work beyond the demonstration

Use these as end-to-end acceptance cases for the existing editor work. Each row must work with the keyboard and leave a checkable project, output or diagnostic.

| Workflow | Existing owner and next refinement | Independent result |
| --- | --- | --- |
| First real project | O2b, O3, W. Offer recent boards, open another, or try a writable demo. Show missing assets and the first useful check in context. | Keep L2's five-user study. At least four open their own board unaided in under 90 s. Separately time the first correct check and a repeat visit. |
| Schematic to board | C4, U4d/e, W. Edit across sheets, annotate, assign a footprint and show net and placement consequences before sync. | ERC, netlist and board parity after save and reopen. Preserve unrelated fields, hierarchy and placement. |
| Board layout | C2, U4c, U2f. Keep active layer, net, units, snap, via and clearance visible while moving, routing or tuning. Resolve ambiguous picks at the cursor. | Replay a locked part, differential pair, layer change, local undo and zone refill. Exact geometry and no new unintended DRC results. |
| Libraries and rules | U4e/f/k, T-C. Preview both pads and body, show pin compatibility, inherited values and the source of an effective rule. | A deliberately mismatched footprint and an invalid unit cannot silently propagate. Reopen with the same effective settings. |
| Review and collaboration | U4j, W, A7d. Group edits by purpose and author, cross-probe from diff, keep stale and external changes distinct. | Open a competing edit, resolve it, restore one version, preserve unrelated work and reopen in the second editor. |
| Manufacturing | C1, C3, C5, U4g/m. Show outdated fill, unannotated refs, exclusions, front/back, origin and drill coverage before handing off. | Inspect the produced Gerbers, drill, BOM, placement and ZIP independently. Tampered and stale outputs cannot pass. |
| 3D, simulation and imports | U4h/i/m. Name missing models, unavailable solvers and unsupported imports. Preserve diagnostics on cancel or retry. | Test one supported example and one missing dependency per platform. Compare dimensions, orientation, trace values or reported omissions. |
| Extensions and settings | S3, U4l/n, O3d. Show runner, trust, file boundary, offline state and fallback. Let people disable agent UI without hindering editing. | Test offline startup, a rejected permission, a stopped plugin, missing executable, lost session and restart. No false success or unexpected writes. |

Extend the [L2 sessions](2026-12-09-release/L2-human-and-real-machine-checks.md#work-in-order) with one novice and one expert task per visit. Counterbalance Kelvin and KiCad on equivalent copies. Record completion, time, unnecessary actions, wrong turns, help and confidence. Check keyboard and assistive technology in real windows, including high scale, reduced motion and a long translated string. Use five participants to find failures. Avoid broad speed claims from that sample.

## 3. Reduce agent work per correct outcome

An agent that needs fewer turns but misses a net is worse. First measure **clean tasks completed**, then total spend and elapsed time per clean completion, including retries and failed runs in the numerator. Keep the preregistered comparison unchanged. Treat additional measures as diagnostics.

1. **Remove wasted reads.** Log per-run tool name, argument and response sizes, result type, redacted error class, revision, elapsed time and next action in the offline benchmark. Separate discovery, rereads, repeated DRC, scripts, screenshots, retries and time waiting for a human. Keep project content local. Identify the three most expensive recurring sequences by failed tasks and total cost.
2. **Return the smallest sufficient evidence.** Keep startup within the [text budget](../ax/text-budget.md). Put one tight example on a relevant search hit. Return a count, scope, projection and working cursor for large results. Expose stable IDs before long descriptions. Offer a crop after a spatial question and avoid unsolicited full-board images. A change should return a bounded delta, unresolved work, check coverage and persistence state.
3. **Reuse verified work safely.** Measure the baseline, changed region and final full check separately. Reuse a baseline only for the identical design, rules, netlist, fill state and checker settings. Invalidate on external edits, undo and rule changes. Local feedback is provisional. Before a guarded save, prove equivalent coverage or run the full required check. Compare every optimized result with the uncached path.
4. **Make recovery cheap.** On a bad argument, give one valid correction that can run in this session. On a failed save, offer inspect, undo or save again after correction. On a long job, return a job ID, actual progress, stop support, remaining work and a resume path. Preserve safe completed work on cancellation. Keep permission errors distinct from missing capabilities.
5. **Choose new shortcuts from evidence.** Use A9b's transcript threshold. Start with differential-pair setup, layer images, design changes and review. Compare one compact script with existing multi-call traces on identical projects. Prefer a better example or default projection when that solves the failure. Check shell fallbacks and tool errors even when grades improve.

**Proposed engineering targets, separate from public claims.** For fixed offline tasks, one call after open for a position and clearance question, one for a targeted picture, and at most three for inspect, propose and verify a bounded change, excluding human decisions. Target a 30% drop in median redundant calls and 25% less weighted usage per clean completion versus the frozen Kelvin build. Stretch goal against KiCad is half the weighted cost with equal or better completion. Publish only the comparisons the actual intervals support.

The campaign uses [A9d](2026-12-09-release/A9d-families-for-the-rest-of-the-product.md) plus existing design, route and review families, changes to existing designs, setup, libraries, simulation, fabrication and the app path. Include a held-out migrated design, missing asset, ambiguous reference, interrupted save and back-side finding in appropriate families. Track exact task and model hashes. Report family-level completion and failure examples alongside aggregate tokens, cached and uncached input, output, tool calls, shell escapes, errors, verification time and wall time. Report unavailable metrics as unknown.

## 4. Make interaction speed a release property

Use the [original performance goals](2026-11-16-agent-native-eda.md#performance-targets) and [existing benchmark](../../xtask/src/bench_app.rs). Instrument input, engine work, scene encoding, upload, GPU completion and presentation separately. Keep one end-to-end clock. Do not add phase medians from overlapping threads. Proposed thresholds below are engineering targets until a quiet baseline confirms feasibility.

| Path | Measure and target | First experiment and correctness check |
| --- | --- | --- |
| Project open | Process start to first useful frame, first successful pick and editing ready. Retain the original largest-board goal under 500 ms. Report cold and warm separately. | Trace [open](../../crates/app/src/shell/open.rs), parse, connectivity, stock libraries and scene construction on pic_programmer, StickHub, video, Jetson and VME. Defer invisible editors and thumbnails. Never enable a connectivity-dependent edit early. |
| Pan, zoom, drag, route | Existing frame budgets are 8.33 ms on the RTX 4070 Ti and 16.7 ms on the UHD 770. Preserve the benchmark's p95 and worst-frame checks. Include a million-primitive scene. | Trace [scene updates](../../crates/render/src/scene.rs), hit testing and GPU work. Bound invalidation to changed items before adding caches. Verify selection, cursor anchor, dimming, vias and reference text after each edit. |
| Keyboard and checks | Palette and selection respond next frame. Incremental DRC goal under 10 ms. Show progress and cancellation beyond 100 ms. | Measure keystroke to visible result, move to updated markers and undo to restored markers. Discard old-revision work. Compare the accepted result with a full check. |
| Local MCP | Proposed warm no-op p95 under 5 ms, warm one-part read under 10 ms on the reference machine. | Replace the [20 ms wait](../../crates/cli/src/mcp.rs#L228) with a completion signal if tracing confirms it. Replay 1,000 calls plus cancel, disconnect, ping and overlapping input. Check every response ID. |
| Memory and idle | Proposed resting footprint at least 20% below the new Jetson baseline with no frame regression. No sustained growth after warmup across 50 open, edit and close cycles. | Split engine, CPU scene, GPU allocations, undo history and reclaimable memory. Measure coverage allocation per visible layer, hidden documents and temporary image buffers. Trace redraws at rest. Keep an optimization only when high-DPI redraw and switching layers still meet budget. |
| Route and Stop | Use the [router targets](../../xtask/checks/router-targets.tsv), including 200 ms stop latency and zero new violations on retained copper. | Profile connection setup, stamping, search, commit and cancellation separately. Check keepouts, area sizes, cache invalidation and deterministic ordering before chasing throughput. |

**Measurement procedure.** Use a pinned `perf` build on an idle reference machine. Log build hashes, board hashes, stock version, OS, display scale, GPU, driver and background load. Keep L2's three clean runs. For new microbenchmarks use at least 30 samples after warmup, retain raw timings and maximum stalls, and report p50 and p95 only when meaningful. For expensive opens show each run. Record CPU and GPU frame time separately from input-to-display latency. A steady average can conceal a single unusable interaction.

**Routing sequence.** Continue [R1's existing schedule](2026-12-09-release/R1-gate.md). First reproduce VME length, Thor dangling via, Mixer thermal and Stop failures on the stored rows. Validate stage A on stripped boards with KiCad before stage B. Keep independent fixture labels separate from inference. Report attempted, connected, kept, remaining, timeouts and unrouted reasons, plus vias, length, return path and quality regressions. Require no false completion, preserve locked copper, allow local repair and give the person a reason for each failed connection. A timeout is a result. Do not spend another whole-suite run per merge.

## 5. Decide what ships

Use the existing [L3 checklist](2026-12-09-release/L3-release-gate.md). The following order adds evidence where the current checklist is weak. Each checkpoint names the build, inputs, command, outcome and evidence location. A package marked merged cannot substitute for a passing result.

1. **Candidate identity.** Pin the app, CLI, xtask, stock data and package to one source tree. Log hashes. Verify the scene inventory before snapshots. Record the actual supported platforms, solvers, hardware checks, external tools and missing stock models. Start the L3 results file on the candidate. Keep the owner's unrelated site and README changes separate.
2. **Data integrity.** Run the replay, targeted real-disk failures and the current workspace suite. Classify ignored tests by reason. Select and run the release group explicitly. Compare selected and executed names. Keep a reason for each outstanding hardware or interactive case. Run through `blaze` using the configured build seat, private scratch, offline settings and KiCad wrapper rules.
3. **KiCad compatibility.** Run the full G4 roundtrip, project roundtrip, DRC, ERC, plot and manufacturing comparisons. Include older-format upgrades and the independent fabrication oracle. Resolve G5 by reading each parity row. Report exact totals, mismatch files and deviations. Any unexplained loss, additional net change or new rule violation blocks the affected operation.
4. **Real use.** Run W, U and O scenes on the pinned app with required project fixtures. Confirm the expected state before comparing images. Then do the L2 real-window tasks, on-device shortcuts, scale changes, long names, reconnect, cancellation, assistive technology, offline launch and a clean-machine install, upgrade and uninstall. Verify project data survives. Reopen produced files independently.
5. **Speed and claims.** Repeat the quiet app, CLI and router runs. Check README and site figures against the candidate and the actual metric. Lock the agent manifest and comparator, record estimated usage, obtain campaign approval, and run once under the agreed cap. Preserve transcripts and project hashes privately. If evidence is missing, omit comparative claims. Never infer agent efficiency from tool count or schema size.
6. **Final decision.** General availability requires zero outstanding loss cases, silent incomplete results or hidden approval risks, passing independent file and fab checks for advertised outputs, green required router stages, working installers and a verified way to complete the central workflow. A limited preview is a separate owner decision. It must still meet the file-safety bar. Any unsupported capability must say what is missing before it can affect a project.

### First commands on the candidate

Use the release team's seat environment. `KELVIN_BIN` and `XTASK_BIN` must identify the same build. The following commands start the check. G1–G13 and the program-specific oracles remain in L3.

```sh
git rev-parse HEAD
"$KELVIN_BIN" --version
"$XTASK_BIN" agent-text --kelvin "$KELVIN_BIN"
python3 docs/audit/2026-12-12/replay.py \
  --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" \
  --stickhub "$KELVIN_REF/kicad/demos/stickhub"
python3 docs/audit/2026-12-12/routing.py --kelvin "$KELVIN_BIN"
blaze check --workspace --all-targets
blaze test -p kelvin-engine --lib
blaze test -p kelvin-engine -p kelvin-app --test '*'
blaze test --no-fail-fast --workspace --exclude kelvin-engine
"$XTASK_BIN" release-tests
```

Expected results are an exact version match, an approved text hash, all positive controls intact, zero unresolved replay failures, all 18 routing measurements checked against their expected outcomes, no test failures and every selected release case accounted for. Record a blocked prerequisite explicitly. A skipped or mismatched binary does not count as a pass.

### After a reliable first release

Prioritize by observed task failures. First, extend selection-based fixes to groups of related violations with one reviewable diff. Second, give repeat projects reusable, inspectable rule and fabrication presets that preview their impact before application. Third, use the deferred router work and W5D only where traces show global routing or multi-window work limits completion. Measure each addition against the same task, verification and memory budgets. Keep the smallest intervention that improves the result.
