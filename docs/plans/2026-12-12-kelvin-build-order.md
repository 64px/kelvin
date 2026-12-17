# Kelvin build order

**Start with 01–04.** Protect a designer’s files, check the ZIP they actually send, stop agent searches losing results and remove a repeated search. All four can be built against the current branch. The next visible improvement is a drag that lands where it was previewed.

**Goal** · A designer can edit a board, ask for help and send it for fabrication without redoing work or guessing what changed.

**Architecture** · Rust owns the edit, its revision, checks and undo. Rune and the agent use the same result. Keep KiCad 10.0.8 file behavior, ordering and numerical results. Add Kelvin-specific assistance around the existing commands. Record any permitted port correction in [deviations](../deviations.md) with its code.

**Stack** · Rust, Rune, wgpu, the existing JavaScript and MCP tools, Python for offline replays.

## The list

| Order | What the designer gets | When to start |
| --- | --- | --- |
| 01–04 | Safe recovery, verified ZIP, complete searches, faster connection checks | First, independent of pending 0.2.0 work |
| 05–06 | A predictable drop and vias that move together | Manual router now. Connect the screen in 16 |
| 07–10 | Faster, shorter agent answers, useful pictures and working help | Existing tools now. Keep 03 before 07 |
| 11–13 | Preview a repeated move, test two speedups, prevent misleading claims | Independent engine and offline work |
| 14–16 | Honest save and preview states, readable approvals and better routing controls | Join each active change as it lands |
| 17–19 | “Fix this”, real copper-path review and “Repeat this move” | Use the matching editor and router changes |
| 20–22 | Daily work, responsiveness and release checks | Prepare cases now. Judge one integrated build |
| 23–26 | Compare alternatives, pin distances, remember bench notes, reuse settings | Follow the dependencies below, outside the first release gate |

<details>
<summary><strong>All 26 tasks in one checklist</strong></summary>

- [ ] 01 · Restore a draft without losing another file
- [ ] 02 · Check the ZIP that leaves Kelvin
- [ ] 03 · Give agents every matching part exactly once
- [ ] 04 · Stop repeating a search for a missing connection
- [ ] 05 · Drop a trace where the preview stops
- [ ] 06 · Move selected vias as a group
- [ ] 07 · Count once and answer the question
- [ ] 08 · Stop making quick agent calls wait
- [ ] 09 · Show the correct side in one picture
- [ ] 10 · Make the first command work
- [ ] 11 · Preview one move across matching channels
- [ ] 12 · Spend less time drawing connection guides
- [ ] 13 · Reject misleading benchmark results
- [ ] 14 · Finish recovery and make save results unambiguous
- [ ] 15 · Put the consequences next to the decision
- [ ] 16 · Let designers stay in the middle of a route
- [ ] 17 · Let “fix this” use what the designer selected
- [ ] 18 · Flag real detours and preview a local repair
- [ ] 19 · Apply one repeated move without copying the whole layout
- [ ] 20 · Check each daily workflow as its owner finishes
- [ ] 21 · Measure speed and cost per correct job
- [ ] 22 · Decide whether to ship
- [ ] 23 · Try two layouts on the same canvas
- [ ] 24 · Turn a measurement into a relationship
- [ ] 25 · Carry a bench observation into the next revision
- [ ] 26 · Reuse settings and fixes that worked

</details>

**Scheduling** · If there is one free engineer, follow the numbers. With spare capacity, 01, 02, 03 and 04 have separate edit paths. A router specialist can begin 05 at once. Keep 05 and 06 together, and 03 and 07 together. The other tasks through 13 can start whenever their files and a suitable test slot are available. A data-loss or wrong-result failure takes priority over a speed experiment.

**What can start now** · The named slice can be developed and proved on the existing branch. App wiring, shared command changes and release acceptance are listed separately. No need to wait for all of 0.2.0. No additional feature below becomes a release requirement just by appearing here.

<details>
<summary><strong>How I checked for overlap</strong></summary>

I compared the [release register](../progress/release-exec.md), package briefs and handoffs against local release worktrees at `07a1ee8b4`. The comparison included changes since each merge base, staged and working files and untracked source files. I repeated the scan at `77b2c18fa` across 57 local release worktrees and compared the paths for 01–13 with the results. A new overlap in the agent module moved the shared cache to 21. The operations below stay independent of pending release edits within their stated scope. This is a point-in-time check of local work. A remote edit that has not reached this machine can still overlap. At `e60042545` I checked all 33 implementation and test paths named in 01–13 again across the 57 worktrees. There were no matching paths in their unmerged or local changes.

| Active work | Keep with the current owner | Safe separate work |
| --- | --- | --- |
| Opening projects, O-L | `crates/app/src/autosave.rs` and first-run UI | History and command-line recovery |
| Agent review, A7d, and benchmark, A9d | `crates/cli/src/surface.rs`, `crates/ax/src/do_tool.rs`, `crates/app/src/shell/attach.rs`, attached benchmark host | Query completeness, read speed, local transport timing, image targeting and offline claim checks |
| Editor, W5B/C, U5, U4c2/c3/m | Split view, selection, inspector, routing HUD and fabrication screens | Manual drag behavior and ZIP contents |
| Automatic routing, R0c and R1 | `crates/engine/src/router/router_tool.rs`, `crates/engine/src/core/pcb_route.rs`, intent, power review and repair | Manual drag internals, path cache and guide selection |
| Setup, C2/C4/C5 and U4k | Rules, presets, shared command and query registration | Matching and preview inside the existing multichannel query |

Before taking a card, refresh `git worktree list --porcelain` and the register. For each related checkout run `git -C "$TREE" diff --name-only v02...HEAD -- crates xtask tools` and `git -C "$TREE" status --short --untracked-files=all -- crates xtask tools`. Check new handoffs too. If a path is now in use, split out its integration change or leave it to its owner. Keep independent work in a separate change. Do not edit a release checkout belonging to someone else.

</details>

## Work independent of the release

Open a group for the files, steps and proof required. All tasks are still open. The [original audit](../audit/2026-12-12/README.md), [routing examples](../audit/2026-12-12/routing.md) and [engine experiments](../audit/2026-12-12/engine.md) contain the evidence.

<details>
<summary><strong>01–04 · Protect the work and remove the measured delay</strong></summary>

### 01 · Restore a draft without losing another file

- [ ] **Build** in `crates/engine/src/vcs/local_history.rs`, `crates/engine/src/vcs/recovery_offer.rs` and `crates/cli/src/recovery.rs`. Reserve unique staging and rollback directories exclusively. Only clean directories owned by this restore. Compare the offered snapshot and file contents, including missing files, again under the project lock before replacing anything. Keep the backup and offer a refresh on conflict. Preserve the app’s current entry point until 14.
- [ ] **Prove** in `crates/engine/src/vcs/tests_history.rs` with `blaze test -p kelvin-engine --lib restore` and **Replay** below. All three restore cases must pass. Try a collision with each old temporary name, an edit made after the offer, an interrupted write and a failed rollback. The unrelated file and newer edit survive. The user can still locate a recoverable copy.

### 02 · Check the ZIP that leaves Kelvin

- [ ] **Build** in `crates/plugins/src/export/fab_check.rs` and `crates/engine/src/fab/bundle.rs`. Reuse `crates/engine/src/gerber/archive.rs`. Check the actual archive entries, layers, drill data and content against the export for that revision. Distinguish board preflight, folder and ZIP. If identity cannot be established, say “unchecked”. Read entries in memory with bounded sizes. Preserve existing manufacturer file formats.
- [ ] **Prove** with **Replay** and `blaze test -p kelvin-plugins fab_check`. Add the missing cases in `crates/plugins/src/export/fab_check.rs`. A known good export passes. A README-only ZIP, duplicate layer, stale board, swapped drill or missing copper cannot pass. Check both the standalone CLI and agent export. The upload screen follows in 20.

### 03 · Give agents every matching part exactly once

- [ ] **Build** in `crates/plugins/src/prelude.js` and `crates/plugins/kelvin.d.ts`. Use `crates/engine/src/ax/find.rs` if needed. Preserve the next page marker on script results. Merge overlapping filters by stable identity, preserve order and apply the page offset once. Nets need their own identity. Keep projected fields and the true total.
- [ ] **Prove** in `crates/plugins/src/tests_agent.rs` and `crates/engine/src/ax/tests/paging.rs` with `blaze test -p kelvin-plugins find`, `blaze test -p kelvin-engine --lib ax::tests::paging` and **Replay**. Compare actual ordered names, including page boundaries. Expect all 94 StickHub parts, all 63 C/D parts and both GND and +1V8. Empty and overlapping filters must terminate correctly.

### 04 · Stop repeating a search for a missing connection

- [ ] **Build** in `crates/engine/src/pcb/connectivity/from_to_cache.rs`. Remember empty results under the same connectivity snapshot, mode and pair of endpoint expressions. Index each pad’s two names. Discard results finished after a rebuild. Do not hold a lock across graph traversal. Preserve wildcard, ambiguous and multiple-path behavior.
- [ ] **Prove** with `blaze test -p kelvin-engine --lib from_to_cache` and the [StickHub experiment](../audit/2026-12-12/engine.md#1-a-connection-that-does-not-exist). Compare the **unchanged** R8 rule on both binaries. Repeat after adding a connection and after undo. R7 must still report 1.422 mm under the strict control. Compare complete finding lists. The earlier 0.86 s and 0.07 s used different test rules. They are not a measured cache speedup.

</details>

<details>
<summary><strong>05–06 · Make the manual router predictable</strong></summary>

### 05 · Drop a trace where the preview stops

- [ ] **Build** the manual drag calculation beside `crates/engine/src/router/pns_dragger.rs` and `crates/engine/src/router/pns_router/mod.rs`. Keep the existing exact port available. On a disposable route branch, find the closest verified position along the attempted move without jumping through an obstacle. Bound the search. Keep the exact candidate geometry and revision for drop. Preserve explicit force and cancel behavior. Do not change the autorouter.
- [ ] **Prove** in `crates/engine/src/core/route_tests.rs` with `blaze test -p kelvin-engine --lib drag` and **Routing**. All six approaches to X = 18 mm must reach the same legal boundary, at least the demonstrated 17.5 mm on this fixture. Save and reopen. A stale preview cannot commit. The public coordinate readout belongs to 16.

### 06 · Move selected vias as a group

- [ ] **Build** the dispatch guard in `crates/engine/src/router/pns_router/mod.rs` first. Never silently use only the first selected via. Then use one shared displacement, led by the via under the pointer, in `crates/engine/src/router/pns_multi_dragger.rs`. Collect attached traces on every layer once. Validate the entire result before one commit. If unsupported, refuse before any mutation. Coordinate with 05 on the common files.
- [ ] **Prove** in `crates/engine/src/core/route_tests.rs` with the drag command and **Routing**. In all three modes, each selection order must save X positions `[20,22,22]`. The single-via control stays `[20,22,20]`. Try a shared trace, mixed nets, inner layers, an unselected neighbor, a locked via, a blocked exit, cancel and one undo. Refusing a partial move is a safe interim fix. Only the successful group move closes this task.

</details>

<details>
<summary><strong>07–10 · Make the agent fast and easy to use</strong></summary>

### 07 · Count once and answer the question

- [ ] **Build** after 03 in `crates/engine/src/ax/find.rs` and `crates/engine/src/ax/summary.rs`. Share net counts within a single request. Make an unfiltered name lookup skip unnecessary geometry work. Calculate only the requested columns and prepare project rule classes once per query. Make `crates/engine/src/ax/recipes.tsv` point to one compact local count using the existing find tool. Check completeness and include ties. Keep the four default tools. Decide on a built-in shortcut from the traces in 21. If agents need details after a short answer, return stable object IDs and a working way to request the rest.
- [ ] **Prove** with `blaze test -p kelvin-engine --lib ax::tests` and the [16-net and top-result checks](../audit/2026-12-12/engine.md#4-answering-an-agent). Verify one and many reads, changed rules, undo, redo, draft rejection, an empty board and a tie. Both paths must agree. StickHub’s top result is GND with 49 vias. Video’s is GND with 104. Measure request plus reply, latency and memory separately. Check `"$XTASK_BIN" agent-text --kelvin "$KELVIN_BIN"` after changing discovery text. Keep detailed examples out of startup instructions.

### 08 · Stop making quick agent calls wait

- [ ] **Profile** `crates/cli/src/mcp.rs`. Separate input, execution, completion and output. If the 20 ms input wait delays a finished request, wake the owner on completion. Preserve request IDs, progress, ping, cancellation, disconnection and EOF. No changes to A7d’s command schema or session files.
- [ ] **Prove** in `crates/cli/tests/mcp.rs` with `blaze test -p kelvin-cli --test mcp`. Alternate 1,000 warm no-op and part lookups on the same machine. Target p95 below 5 ms and 10 ms respectively. Compare overlapping input and long jobs. Drop the change if the wait is elsewhere.

### 09 · Show the correct side in one picture

- [ ] **Build** in `crates/ax/src/ax/picture.rs` and `crates/ax/src/ax/picture/views.rs`. Resolve a focused object or finding once. Respect an explicit layer override. Otherwise choose the relevant side for unambiguous parts. Show actual side and scale. Reuse the same bounds for comparisons. Avoid changing the shared tool declaration until 15.
- [ ] **Prove** in `crates/ax/src/ax/picture/view_tests.rs` with `blaze test -p kelvin-ax picture`. Inspect front, back and multi-layer crops. One render must show StickHub U1 on B.Cu with readable pad labels. Compare against the [earlier crops](../audit/2026-12-12/README.md#9-back-side-evidence-costs-extra-calls).

### 10 · Make the first command work

- [ ] **Build** in `crates/cli/src/main.rs` and `crates/ax/src/ax/shell.rs`. Dispatch Kelvin help before project I/O, identify the program correctly and preserve KiCad-compatible arguments. Accept `--json` before or after a Kelvin subcommand. A bad option must return one parseable error with a valid correction.
- [ ] **Prove** from an empty scratch directory. Run `"$KELVIN_BIN" --help` and `for cmd in plugin mcp api render ax; do "$KELVIN_BIN" "$cmd" --help || exit 1; done`. Repeat under `ax` for summary, inspect, find, check, review, render, diff and setup. Expect exit 0, no project creation or server. Compare `ax --json find` with `ax find --json` on the same project and test `--refr` and U999 separately.

</details>

<details>
<summary><strong>11–13 · Prepare reuse and test the remaining performance ideas</strong></summary>

### 11 · Preview one move across matching channels

- [ ] **Build** a read-only option on the existing `board.multichannel_areas` query in `crates/engine/src/core/pcb_multichannel.rs` and `crates/engine/src/core/pcb_multichannel_areas.rs`. For an unrouted part, compare the source’s before and after positions relative to an anchor. Map that offset through each matching anchor’s rotation. Return the board revision, candidate IDs, old and proposed positions and reasons for skips. Skip locks, attached copper, ambiguous matches, collisions and local changes. Leave normal full-layout copying unchanged.
- [ ] **Prove** in `crates/engine/src/core/pcb_multichannel_tests.rs` with `blaze test -p kelvin-engine --lib multichannel`. Check an exact match, a 180° match and a locked exception. Preview must leave all files, history and geometry untouched. Apply and undo follow in 19.
- [ ] **Optional speed test** in `crates/engine/src/pcb/connectivity/topo_match.rs`. Group by footprint and pad count before detailed matching. The mixer has 192 viable pairs out of 676 per channel comparison. Run `blaze test -p kelvin-engine --lib topo_match`. Keep the change only if whole-query time improves with identical mappings, tie order and mismatch explanations. The preview does not depend on this optimization.

### 12 · Spend less time drawing connection guides

- [ ] **Measure first** in `crates/engine/src/pcb/connectivity/ratsnest.rs`. Count how many candidate pairs reach the sort on real boards with many copper islands. If the cost matters, keep the nearest three and preserve KiCad’s order on ties. Do not cache every pair.
- [ ] **Prove** with `blaze test -p kelvin-engine --lib ratsnest` and a before/after comparison of the ordered guide endpoints on those boards. Include equal distances, shared zones and fewer than three pairs. Record a decision to keep the original if the benefit disappears. No release dependency.

### 13 · Reject misleading benchmark results

- [ ] **Build** the offline checks in `xtask/src/bench_agent/stats.rs` and `xtask/src/bench_agent/claim.rs`. Validate one matched set of jobs, seeds, models, tool versions and costs. Reject duplicated runs, repeats counted as new designs, mismatched models, missing costs and incomplete pairs. Leave the A9d runner and experiment design with A-1.
- [ ] **Prove** with **Replay** using the candidate xtask. The synthetic control passes and five bad sets are refused. Coordinate any change to the shared run format with 21. No paid calls, schedules or public performance claims.

</details>

## Join the current 0.2.0 work

These are additions to existing owners’ work. Their branch must contain the relevant handoff before changing shared paths. If a handoff already passes a case, record the proof and close that part.

**Current holds** · C2 must preserve custom rules and return the requested settings. A9d needs a real attached session. U4m needs the BOM test reconciled with the new dialog. The combined R0c and S4a changes still need proof of intent, plane handling, partial keep and undo. Leave those corrections with the release owners.

<details>
<summary><strong>14–16 · Files, approval and everyday editing</strong></summary>

### 14 · Finish recovery and make save results unambiguous

- [ ] **After 01 and O2b**, connect the same recovery check to `crates/app/src/autosave.rs`. Only that screen waits for the opening changes. Test a file edited while the prompt is open, decline, disk full and recovery after a crash. Keep the existing project usable.
- [ ] **With A7d**, use `crates/cli/src/surface.rs`, `crates/ax/src/do_tool/parse.rs`, `crates/ax/src/do_tool.rs`, `crates/ax/src/do_keys.rs` and `crates/cli/src/session.rs`. Validate before creating anything. A preview must write zero files. Return separate applied, saved, blocked and replayed states, original and current revisions and one safe next action. Bind retries to project and request. Reusing a key for different input must fail without changes. For a long job include its handle, cancel support, retained work and a way to resume. Distinguish missing capability from denied permission.
- [ ] **Prove** with **Replay**, `blaze test -p kelvin-cli --test mcp` and the [save cases](../audit/2026-12-12/README.md#6-applied-saved-and-replayed-need-distinct-answers). Reopen in a second process. A refused save or retry after undo must never imply the old edit is on disk. Decline a stale restore by mouse and keyboard.

### 15 · Put the consequences next to the decision

- [ ] **With A7d, U5, W5B and O3d**, join `crates/app/src/shell/agent.rs`, `crates/app/src/shell/ghost_diff.rs`, `crates/app/src/shell/agentbar/view.rs`, `crates/app/src/shell/workspace/sync.rs` and `crates/app/src/shell/checks.rs`. Use available inspector space. Show the part, direction, units, side, affected files, permissions, check coverage, new problems and controls together. Show progress, stop and refresh. Block stale approval, including its shortcut. Keep pending, failed and unchecked states distinct.
- [ ] **Prove** with **Scenes**. At 960 × 640 “Move U2 right by 3 mm” must expose the same 51 new violations as the wide fixture. Both footprint names, both pads, the stale reason and actions must fit or be reachable. Reject returns to the selection. Use 09 for a consistent crop.

### 16 · Let designers stay in the middle of a route

- [ ] **After 05–06**, join U4c2, U4c3 and R-2 in `crates/engine/src/router/router_tool.rs`, `crates/engine/src/core/engine_route.rs`, `crates/app/src/shell/tools/route.rs`, `crates/app/src/shell/tools/route_hud.rs` and `crates/app/src/shell/tools/select.rs`. Expose requested and applied coordinates, the obstruction and limiting rule. Keep the pointer free and show the legal copper. Show net, layer, width, clearance, snap and units where relevant. Resolve overlapping picks near the cursor.
- [ ] **With W5C**, add a hold key and a visible Peek action in `crates/app/src/shell/workspace/split.rs`. Release or Escape returns to the same unfinished trace, point, layer, tool and zoom. A warning should jump to its exact pin, with Back restoring the view and list position.
- [ ] **Prove** with **Routing**, **Scenes** and `blaze test -p kelvin-app route`. Repeat with fast and slow movement, a keyboard-only user, a locked item and cancel. Count corrective clicks. The target is one successful drag with none.

</details>

<details>
<summary><strong>17–19 · Make an edit once, by hand or with an agent</strong></summary>

### 17 · Let “fix this” use what the designer selected

- [ ] **After the relevant parts of 03, 09, 14–15 and W5C**, carry project, revision, selected object IDs, sheet, side, nearby wiring, locks and allowed changes through `crates/app/src/shell/attach.rs`, `crates/app/src/shell/agentbar/mod.rs`, `crates/engine/src/ax/handles.rs` and `crates/engine/src/ax/changes.rs`. Reuse the existing command preview for people and agents. Return just the changed items, unresolved problems, coverage and save status. Keep a manual path. Preserve human edits made during review.
- [ ] **Prove** with `blaze test -p kelvin-app attach`, **Scenes** and the [six-step pin repair](2026-12-12-kelvin-release-plan.md#2-make-one-workflow-exceptional). Test stale, read-only, stop, reject, refine, accept, undo, redo, save and reopen. A designer should be able to predict the effects before approval. Group repeated failures only once one finding works end to end.

### 18 · Flag real detours and preview a local repair

- [ ] **With R1-S4a/S5a/S5b**, extend `crates/engine/src/ax/review/power.rs`, `crates/engine/src/ax/review/mod.rs` and `xtask/src/bench_agent/grade.rs`. Use the intended pin pair, actual connected copper, vias and available return-path evidence. Distinguish rule errors, quality advice and unknowns. A via alone is not a fault. Explain uncertain planes and multiple paths without guessing.
- [ ] **With R1-S10a/b/c and S11a/b**, highlight the path, preserve locked and unrelated copper, show before and after, explain failures and let the user keep individual repairs. Use `crates/engine/src/core/pcb_route_report.rs` and `crates/app/src/shell/tools/route/autoroute.rs`. The manual drag tasks do not wait for this.
- [ ] **Prove** with **Routing** and `blaze test -p kelvin-engine --lib ax::review`. Distinguish a direct 4 mm route, a 24 mm route with two vias between the same pads and a 14 mm placement issue. Keep check counts separate. Follow the [router gates](2026-12-09-release/R1-gate.md) for independent labels, held-out boards, scoring, stop and retained copper. Do not duplicate that router project.

### 19 · Apply one repeated move without copying the whole layout

- [ ] **After 11 and the U4c3 selection handoff**, use `crates/engine/src/core/pcb_multichannel.rs`, `crates/engine/src/core/commands.rs` and `crates/app/src/shell/tools/select.rs`. Wait for the shared registry owner only if a new command is necessary. Start with an existing batch of explicit moves. Show the matching channels inline, with a checkbox and reason for each skip. No modal for a single normal move. Recheck revision, anchors, locks and clearances before applying. Give the agent the same preview and chosen subset.
- [ ] **Prove** with `blaze test -p kelvin-engine --lib multichannel` and **Scenes**. Move C11, preview C21 and rotated C31, leave locked C41 alone. Test one, both and neither. One undo must restore only the repeated move. No copied fields, routes or local exceptions. Measure time and wrong moves against manual placement.

</details>

<details>
<summary><strong>20–22 · Finish the existing release without duplicating it</strong></summary>

### 20 · Check each daily workflow as its owner finishes

Use the [workflow checklist](2026-12-12-kelvin-release-plan.md#daily-work-beyond-the-demonstration) and each package’s own proof. Keep only gaps that reproduce on the integrated build.

- [ ] **O2b/O3 and W** · Open a real project or writable demo, repair a missing library, resume recent work. Keep the palette, shortcuts, focus and next action clear. Test returning users and new users.
- [ ] **C4, U4d/e/f/k and W** · Edit across sheets, annotate, choose a compatible footprint, inspect the source of a rule and preview board changes. Reject invalid units. Preserve unrelated placement after save and reopen.
- [ ] **U4j and A7d** · Group edits by purpose and author. Jump from a diff to the board. Keep local, stale and external changes distinct. Restore one change without losing another.
- [ ] **C1/C3/C5, U4g/m and 02** · Show fill age, exclusions, reference labels, origin, rotation, side and drill coverage in `crates/app/src/shell/fab_board.rs`. Independently examine Gerbers, drills, BOM, placement and the exact ZIP.
- [ ] **U4h/i/m, U4l/n, S3 and O3d** · Check 3D orientation, simulation, import, export and extensions with one working case and one missing dependency each. Retain useful errors through cancel and retry. Test offline, denied access, a stopped plugin, disabled agents and reconnect.

### 21 · Measure speed and cost per correct job

- [ ] **Prepare now, compare on the candidate.** Use `xtask/src/bench_app.rs`, `crates/app/src/shell/open.rs`, `crates/render/src/scene.rs` and the [performance targets](2026-12-12-kelvin-release-plan.md#4-make-interaction-speed-a-release-property). Separate first useful frame, first pick and editable state. Profile cold and warm open, pan, zoom, layers, routing, selection, cancel and memory after 50 cycles. Keep the 8.33/16.7 ms reference frame budgets, next-frame keyboard feedback, 10 ms incremental check and 200 ms stop targets. Test memory reductions against frame regressions. The existing large-board open goal is under 500 ms. Try reducing the measured resting footprint by 20% while protecting frame times.
- [ ] **After 07 and R-2’s edit to `crates/engine/src/ax/mod.rs`**, use its existing revision cache only if multiple requests still repeat expensive work. Keep draft results separate. Compare cached and uncached values before and after a move, cancel, undo and rule reload. Keep the cache only if total time improves within the memory budget.
- [ ] **With R1-S3c**, compare `crates/engine/src/ax/scene.rs` and `crates/engine/src/ax/check.rs` against full checks. Only reuse results with the same relevant design, rules, fill state and settings. Invalidate on undo, external change and rule edits. A provisional local result cannot authorize a guarded save on its own.
- [ ] **After 13 and the attached A9d runner**, use `xtask/src/bench_agent/run.rs` and `xtask/src/bench_agent/report.rs`. Record retries, repeated reads, errors, shell fallbacks, screenshots, tool time and input/output cost. Count failures in cost per clean completion. Target one call after open for a measurement or image, up to three for a bounded edit and verification. Aim for 30% fewer redundant calls and 25% less weighted usage without losing correct answers. These are targets.
- [ ] **Prove** with the [offline and campaign rules](2026-12-09-release/EXECUTION.md#5-the-agent-benchmark-runs-once). Cover design, routing, setup, review, library, simulation, manufacturing and attached app. Resolve the standalone-versus-attached discrepancy. Decide A9b shortcuts from real repetitions. Keep paid runs and automated schedules off during development. Only the approved campaign can support launch claims. Before accepting numbers, reject incomplete or biased comparisons, reconcile the release gate with the single-run rule and verify the README and website against that exact run.

### 22 · Decide whether to ship

- [ ] **On one pinned candidate**, run the [release commands](2026-12-12-kelvin-release-plan.md#first-commands-on-the-candidate), [human checks](2026-12-09-release/L2-human-and-real-machine-checks.md) and [L3](2026-12-09-release/L3-release-gate.md). Match selected and executed tests. Compare the full file corpus, older upgrades, DRC, ERC, plots and manufacturing output against the required independent references. Reconcile stale scene and test counts from the actual build.
- [ ] **Observe** five people on real hardware. Aim for four opening their own board unaided within 90 seconds. Test both experienced and new users, keyboard and accessibility, high scale, long names, offline startup, installers and recovery. Record retries, wrong turns and confidence as well as time.
- [ ] **Hold release** for data loss, silent partial answers, hidden risks at approval, incompatible output or failed required gates. List unsupported hardware, missing models, solvers and unverified features accurately. A speculative speedup or a new convenience feature is not a launch condition. Publish no comparative claim without the evidence in 21.

</details>

## Product follow-ups

These have value beyond the first release. Start once their specific inputs are ready. They do not block 22.

<details>
<summary><strong>23–26 · Make the next design easier</strong></summary>

### 23 · Try two layouts on the same canvas

- [ ] **After 14, 17 and the local repair in 18**, use `crates/engine/src/core/draft.rs`, `crates/engine/src/ax/changes.rs` and `crates/app/src/shell/ghost_diff.rs`. Compare a connector on two edges at fixed zoom. Show changed traces, added vias, failed checks and unknowns. Both options start from the same revision.
- [ ] **Verify** with `blaze test -p kelvin-app attach` and **Scenes**. Neither option changes the file before acceptance. Keep one or neither. Edits made meanwhile survive. Reject stale options and undo only the accepted draft.

### 24 · Turn a measurement into a relationship

- [ ] **After the measurement and selection controls settle**, use `crates/engine/src/ax/measure.rs`, `crates/engine/src/core/pcb_dimension.rs` and `crates/app/src/shell/tools/measure.rs`. Begin with hole center to straight board edge. Enter 3 mm, preview the move and optionally keep the distance. Store the two stable IDs, side and distance in Kelvin project metadata. Never rewrite a KiCad dimension as an implicit constraint.
- [ ] **Verify** with `blaze test -p kelvin-engine --lib measure` and **Scenes**. Resize, undo and reopen. A deleted edge, lock or second incompatible constraint needs a visible explanation. No silent movement.

### 25 · Carry a bench observation into the next revision

- [ ] **After 02 and 15**, use the verified build identity and `crates/app/src/shell/history.rs`, `crates/app/src/shell/fab_board.rs` and `crates/engine/src/vcs/diff/identity.rs`. Attach a local note and optional photo to TP3 on the fabricated revision. Show it when the same object is selected in Rev B. Keep attachments out of manufacturing output.
- [ ] **Verify** with `blaze test -p kelvin-app bench_note` and **Scenes**. Include a rename, missing image and deleted part whose reference is reused. Keep unresolved notes on the original revision until the user relinks them.

### 26 · Reuse settings and fixes that worked

- [ ] **After C2, U4k and 17**, extend `crates/app/src/setup/profiles.rs`, `crates/engine/src/fab/house_rules.rs` and `crates/app/src/shell/checks.rs`. Preview a prior project’s applicable rules and factory settings as a diff. Group similar verified fixes, let the designer exclude exceptions and undo once. Do not replace the existing preset work. Keep custom target rules when copying settings, including through the palette.
- [ ] **Verify** with `blaze test -p kelvin-app profile` and **Scenes** on two different stackups. Retain local exceptions and reject incompatible values. Revisit [separate windows](2026-12-09-release/W5D-pop-out-editor-window.md) and deferred router work only if a real task still stalls on those limits.

</details>

## Verification shortcuts

Use the existing [build seats](2026-12-09-release/EXECUTION.md#3-builds-five-seats-not-one-build-per-lane), isolated scratch space and offline stock data. Use the tested build’s paths for `KELVIN_BIN`, `KELVIN_APP` and `XTASK_BIN`. Use disposable project copies only. No new local build on the low-space MacBook. Run interactive UI checks on the mini.

<details>
<summary><strong>Exact commands and what counts as a pass</strong></summary>

**Replay** · For a single task, check the named cases against the [recorded baseline](../audit/2026-12-12/replay.txt). Other open failures keep the overall command red. The integrated build needs all controls intact and zero remaining failures.

```sh
python3 docs/audit/2026-12-12/replay.py --kelvin "$KELVIN_BIN" \
  --xtask "$XTASK_BIN" --stickhub "$KELVIN_REF/kicad/demos/stickhub"
```

**Routing** · Inspect all 18 measurements against 05, 06 and 18. This script prints observations. Exit status alone does not prove correctness. Also test the preview, keyboard, undo and saved file on the corresponding app build.

```sh
python3 docs/audit/2026-12-12/routing.py --kelvin "$KELVIN_BIN"
```

**Scenes** · Set `PROJECT_COPY` to a disposable copy of the matching fixture, `SCENE` to the registered name and `OUT` to the assigned scratch directory. For 15 start with `agent-ghost`, `agent-bar-waiting-stale`, `workspace-sync-split`, `sheet-markers-errors` and `footprint-viewer`. Register a focused scene for a new interaction in `crates/app/src/shell/scene_table.rs`. Match [the design bar](../design-bar.md). Judge each image, including long names and both themes, then exercise the actual interaction.

```sh
"$KELVIN_APP" --scene "$SCENE" --size 960x640 --scale 1 --theme light \
  --snap "$OUT/$SCENE-small.png" "$PROJECT_COPY"
"$KELVIN_APP" --scene "$SCENE" --size 1440x900 --scale 2 --theme dark \
  --snap "$OUT/$SCENE-large.png" "$PROJECT_COPY"
```

**For each change** · Record the original failure or baseline, test the same case afterward and name the files and build. Add a regression only for a real bug, an independent expectation or an unguarded contract. Prove the test fails when the behavior is broken. A filter matching zero tests is not evidence. For speed work, keep raw samples from at least 30 warm runs plus cold starts where relevant, p50, p95, worst time, memory and exact output comparisons. Use the [full release checklist](2026-12-12-kelvin-release-plan.md#5-decide-what-ships) for final acceptance.

</details>
