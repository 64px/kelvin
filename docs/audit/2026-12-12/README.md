# Kelvin 0.2.0 release audit

12 December 2026 · [Execution plan](../../plans/2026-12-12-kelvin-release-plan.md) · [Live package register](../../progress/release-exec.md#packages-165) · [Offline replay](replay.py)

**Hold the public release.** A routine restore deleted an unrelated file in a test project. An agent asking for a preview created three files. On a small screen the user could accept a move without seeing the 51 new violations that the same scene reported on a larger screen. Fix the decisions that can cost someone work first.

Kelvin already has the right pieces for a strong first experience. A designer can recognize a board by its picture, locate a problem, see a proposed move over real copper and keep control of the file. An agent can read geometry, change a design and verify it in one call. The breaks happen between those steps. A partial answer looks complete, a successful edit looks saved, and an export folder looks ready while the upload itself goes unchecked.

**Manual routing needs its own release gate.** I also reproduced the three problems in the [designer reports](routing.md). The same blocked drag landed at six different X coordinates. A via group moved partially or stayed put depending on selection order. The review gave the same result for 4 mm and 24 mm supply paths. The [routing replay](routing.py) and [measured output](routing.txt) cover 18 cases independently of the original 14 failed checks.

## What this review covers

I traced the [product goals](../../plans/2026-11-16-agent-native-eda.md), [design bar](../../design-bar.md), [earlier audit](../../progress/release-audit.md), release packages and code on `v02`. I ran the local CLI and its default four-tool MCP server, exercised real and minimal projects, inspected Windows headless scenes, produced a fabrication bundle and tested the benchmark judge with artificial records. The [plan](../../plans/2026-12-12-kelvin-release-plan.md) separates confirmed defects, remaining work on existing packages and new product targets.

| Evidence | How far it goes |
| --- | --- |
| Reproduced | Direct process, filesystem, archive or reply observations on the binaries identified below. All project writes used disposable copies. |
| Visible | A rendered state at the recorded size. No inference about what a click, keyboard or screen reader does. |
| Source or record | Code inspection or existing measurements, with the location to revisit. The release team owns current builds and live integration. |
| Unmeasured | Release-build latency, real-window interaction, fresh KiCad corpus parity, nondemo designs, hardware and new paid agent comparisons. No claim of full certification. |

## Release blockers

### 1. Recovery can erase a folder it never created

**Reproduced · S1b and A4b.** Edit the page title in memory, end the MCP session on EOF, reopen to get the recovery offer, then create `_restore_temp/owner-notes.txt` and a control file in `my_files/`. Accept recovery. Kelvin reported `recovered[1]: t.kicad_pcb`. The control survived. The first file disappeared, with no entry in `git -C .history log --all -- _restore_temp/owner-notes.txt`. An ordinary restore without a collision recovered the draft correctly.

[Local history](../../../crates/engine/src/vcs/local_history.rs#L402) excludes that name from collection and recursively removes the path before creating it. Rollback also uses a fixed `_restore_discard`. [The app](../../../crates/app/src/autosave.rs#L287) and [MCP](../../../crates/cli/src/recovery.rs#L115) share the restore implementation. I exercised MCP. The rollback path is a source finding.

**Fix and prove.** Reserve fresh staging, backup and rollback directories exclusively in the right filesystem. Clean only directories this operation created. Force a name collision, an overlay failure and a failed rollback. Unrelated bytes must survive every case. If rollback fails, expose the retained backup location.

### 2. An old recovery offer can replace a new disk edit

**Reproduced · S1a, S1b and A4b.** After the offer, change the board paper from A4 to A3 on disk. Then `do {recover:true}`. Both the minimal board and StickHub returned to A4 with the agent's draft. The pre-restore history commit retained A3, verified with `git -C .history show HEAD~1:t.kicad_pcb` on the minimal project. This case was recoverable.

[Recovery::note and recover](../../../crates/cli/src/recovery.rs#L98) carry an earlier offer forward. The CLI omits the engine's [changed-file information](../../../crates/engine/src/vcs/recovery_offer.rs#L176). The [app scene](frames/confirm-recover-unsaved-newer-files-960.png) does warn about previously detected changes and defaults to keeping the current files. Its example filenames are staged. Neither that picture nor the old offer proves the files are still the same at the point of restore.

**Related failure.** Occupying `.history` with a file let a session edit in memory. On close, stderr reported that the recovery copy was not written. A new session had no offer. [Recovery writes and completion](../../../crates/cli/src/recovery.rs#L137) need a result the host can act on while the session is still alive.

**Fix and prove.** Bind consent to the offered file set and contents. Recheck at replacement time, keep a changed file, and return a fresh conflict list with a restore-to-copy choice. Exercise edits, additions and removals before and after the offer. Simulate an unavailable history directory and verify a visible, machine-readable warning and a working save-copy path.

### 3. Creating a project bypasses preview and validation

**Reproduced · A3a and A8b.** On six fresh paths, `do {path, create:true, preview:true}` left `.kicad_pro`, `.kicad_sch` and `.kicad_pcb` files in all six. I tried no action, a return value, a thrown exception, an unknown key, a nonexistent plan command, and both code and plan. The last request failed validation after writing the project.

[The contract](../../../crates/cli/src/surface.rs#L19) promises no changes. [do_local](../../../crates/cli/src/surface.rs#L198) calls `agent_create` before [the action parser](../../../crates/ax/src/do_tool.rs#L378) and can return early. Existing-project preview and script rollback worked. U1 moved from 150.75 to 151.75 mm in preview, then read back at 150.75.

**Fix and prove.** Validate the complete request first. Either support an in-memory creation preview or reject the combination before opening a path. Check directory entries, byte hashes, session revision and retry state for preview, invalid requests, thrown code and a successful create. Apply the same contract to recover, save, file writes and plugins.

### 4. A script can silently lose most of the design

**Reproduced · A8c and A3c.** StickHub has 94 parts. An agent using the advertised cursor saw only ten. The native reply can serialize `next_from` but the script array does not expose it.

```js
let seen = 0, from = 0, page
do {
  page = kelvin.find({ kind: "part", limit: 10, from })
  seen += page.length
  from = page.next_from
} while (from && seen < 100)
return { seen, total: page.matches, cursor: typeof from }
```

| Question | Control | Observed |
| --- | --- | --- |
| Walk every part | 94 in one large page | 10 seen, 94 matched, cursor undefined |
| Match C* or D* | 63 with limit 100 | Default returns 50, no usable continuation. At offset 10 the total falls to 43. |
| Find GND and +1V8 | Both found separately | Combined filter returned only GND |

[Engine serialization](../../../crates/engine/src/ax/find.rs#L212) preserves the offset. [The JS wrapper](../../../crates/plugins/src/prelude.js#L224) hides it, then [the union](../../../crates/plugins/src/prelude.js#L273) applies offsets to individual branches. Rows without an ID or reference can share one deduplication key. [The declarations](../../../crates/plugins/kelvin.d.ts) do not teach the full cursor contract. [A8c's record](../../plans/2026-12-09-release/done/A8c.md) covers engine paging.

**Fix and prove.** Deduplicate by stable identity before projecting fields. Sort and page the union once. Make script, serialized result, help and types agree. Verify ordered identities, counts, no omissions and no duplicates through real `do` calls for page sizes 1, 10, 50 and 100, overlapping filters and empty pages. A partial set must never qualify as a completed whole-board review.

### 5. The review action can hide the reason to reject it

**Visible · A7d, U5 and U4a.** [1440×900](frames/agent-ghost-1440.png) shows “DRC near the change: 51 new, 0 cleared” below a proposal to move U2. [960×640](frames/confirm-agent-ghost-960.png) still offers Accept and its shortcut. The warning is absent. I repeated the small case and inspected dark mode. These are nearby checks on a staged move, not a full-board verdict.

[The proposal controls](../../../crates/app/src/shell/agent.rs#L59) and [the canvas DRC label](../../../crates/app/src/shell/ghost_diff.rs#L205) have separate layouts. The raw command also leaves the user to infer direction and units.

**Fix and prove.** Put “Move U2 right 3.00 mm” and the check outcome in the decision area. Show pending, unavailable, stale and worsening checks explicitly. For worsening results, make “Review 51 new violations” the primary action. Keep an explicit way to apply an intermediate edit, preserve the save guard and prevent a stale shortcut from accepting. Re-render both sizes, vary scale and theme, and prove keyboard focus and the resulting revision in a real window.

## Where an agent can make the wrong call

### 6. Applied, saved and replayed need distinct answers

**Reproduced · A2a and A8b.** On a copy of StickHub I ran `kelvin.apply("item.move",{ids:["U1"],dx:mm(1)})` with `save:true`. Verification went from 0 to 518 errors and 0 to 2 warnings. Kelvin correctly refused the write, retained the original board hash and kept the moved part in memory. The MCP reply said `isError:false` and `applied:true` with a nested `saved.no: new_error` in text. When I instead appended a newline externally before an unchecked save, the disk guard correctly refused. Its reason arrived as escaped JSON inside `saved.failed`, again with `isError:false`.

A second experiment saved title ALPHA with `key:"single"`, then requested BETA with the same key. It returned the ALPHA write with `repeated:true`. After undo and save at revision 2, replaying ALPHA returned the revision 1 write although the title was absent on disk. It did not write twice. A host treating an old success as current evidence will describe the wrong file.

[Save result](../../../crates/ax/src/do_tool.rs#L492) · [MCP serialization](../../../crates/cli/src/mcp.rs#L361) · [Retry storage](../../../crates/ax/src/do_keys.rs#L72)

**Fix and prove.** Preserve text and avoid duplicating large results. Give the host a compact status for applied, persisted, blocked, replayed, current revision, original revision and next safe action. A refused save after a successful edit must never suggest replaying the edit. Bind the key to canonical intent and project, refuse a different payload and test an exact retry after undo. Reopen from a second process to judge persistence.

### 7. A folder check can pass while the upload ZIP is useless

**Reproduced · A3e, A6c and C3.** `kelvin pcb fab StickHub.kicad_pcb --preset jlcpcb -o fab` returned exit 5. The independent preflight counted 19 pass, 6 warning, 3 fail and 3 informational results. The ZIP had 12 readable entries. Existing design bytes stayed intact. The job created a [local settings file](../../../crates/engine/src/jobs/project_files.rs#L92).

`kelvin.fab.check({folder:"fab"})` returned `ok:true` and zero problems. After replacing only the ZIP with a valid archive containing a single README, it still returned true. Restoring the ZIP and moving the loose front copper file out made the check fail with `copper_layer_missing`. The [folder reader](../../../crates/plugins/src/export/fab_check.rs#L268) classifies the ZIP as `other`. Its scope differs from both the manufacturer's preflight and [the generated archive](../../../crates/engine/src/fab/bundle.rs#L132).

**Fix and prove.** Show separate results for the board, loose files and exact archive. Check archive entries and their contents against the expected layer and drill set for this board revision. Surface an unchecked archive until that is implemented. Include mismatched revisions, missing copper, duplicate entries, changed drills, a passing control and the existing independent fab comparison. Do not flatten any failed or unchecked requirement into “ready”.

### 8. The benchmark can issue an unsupported efficiency claim

**Reproduced with synthetic records · A1a, A1b, A9c, A9d and L3.** No agent ran. I exercised the actual `xtask bench-agent claim` command. The clean control was three families × 12 seeds × two arms. The reader correctly refused mixed KiCad versions and a candidate record without a grade. The following changes each still produced a claim.

| One change from the control | Accepted outcome |
| --- | --- |
| Repeat seed 1 twelve times in each family | “36 unseen jobs” from three distinct family and seed pairs |
| Different model in the baseline | The sentence named only the candidate model |
| Remove candidate cost | A zero cost ratio and a cheaper claim |
| Add baseline-only seed 52 | 36 pairs reported with 13 seeds in the heading |
| Add a conflicting candidate grade for every key | 36 of 36 clean in the observed file ordering |

[Pair construction and metrics](../../../xtask/src/bench_agent/stats.rs#L187) · [Claim logic](../../../xtask/src/bench_agent/claim.rs#L160) · [Preregistered rules](../../ax/bench-agent.md#the-claim)

**Fix and prove before the campaign.** Freeze an input manifest with project and prompt hashes, model, options, build, comparator, family, seed and repeat. Reject missing and duplicate keys, mismatched models or jobs, and missing cost for a cost claim. Report permitted exclusions separately. Count distinct jobs and cluster repeats by job for uncertainty. Compute labels from included pairs only. Keep the existing minimum of 12 unseen pairs per named family across at least three families, the ten-point noninferiority test and separate upper 90% ratio bounds below 1 for efficiency claims. Recalibrate the control fixture when the manifest becomes mandatory.

### 9. Back-side evidence costs extra calls

**Reproduced · A9a follow-up.** U1 on StickHub is on the back. [The default focused picture](frames/mcp-u1-default.png) superimposes red and blue copper and overlapping labels. `render {view:"board",focus:"U1",side:"bottom"}` failed because [side is 3D-only](../../../crates/ax/src/ax/picture.rs#L274). `focus` plus `layers:["B.Cu"]` also failed. Passing the returned box and B.Cu instead produced [an isolated copper view](frames/mcp-u1-box.png). The requested 15.32 mm box became 19.92 mm with padding.

**Fix and prove.** Resolve the item once, default to its relevant layer, show the active side and scale, and keep the selected pads legible. Support focus with a layer override and an explicit same-extent comparison. Verify a front part, U1, and a finding on the back against their actual geometry. Use the same targeting when someone clicks a review finding in the editor.

### 10. Help and machine errors break the first command

**Reproduced · A3e, A8a and L1.** `kelvin --version` said 0.2.0. Top-level help named `kicad-cli`, an [explicit deferral](../../plans/2026-12-09-release/done/A3e.md), and advertised `kelvin plugin --help`, which exited 2. `mcp --help` tried to open a file. `api --help` and `render --help` exited 1. `ax --help` worked. All eight tested subcommands (summary, inspect, find, check, review, render, diff, setup) rejected `--help` with exit 2.

`ax find --kind part --ref U1 --json` succeeded. Moving `--json` before `find` failed. With `--json`, a missing U999 produced a JSON error, but a misspelled `--refr` flag produced plain stderr. [CLI dispatch](../../../crates/cli/src/main.rs#L43) and [AX parsing](../../../crates/ax/src/ax/shell.rs) own different paths.

**Fix and prove.** Keep KiCad compatibility where required. Give Kelvin-only commands a working help route before project loading. Exercise every published example on a fresh install with no open project. Make every supported JSON invocation emit one parseable outcome on success, usage error and runtime error. Reconcile [MCP cancellation](../../ax/mcp.md#cancelling-a-call) with the implemented [job stop command](../../ax/long-jobs.md).

### 11. Review does not cover every side effect

**Source · A7c, A7d and O3d.** [A7c](../../plans/2026-12-09-release/done/A7c.md) records the missing access label in settings. [Access levels](../../../crates/ax/src/access.rs) distinguish read, design, project and all. A project pin can lower access. [Attached behavior](../../../crates/cli/src/session.rs#L192) describes design review, file-only actions without review and separate Python behavior. [Default tool hints](../../../crates/cli/src/surface.rs#L87) describe `do` as non-destructive even though its local options include recovery. A user consenting to a proposed move cannot infer which other effects need no decision. This review did not run external plugins or test hostile inputs.

**Fix and prove.** Show effective access, project, runner, expected writes and irreversible external effects before starting a run. Keep Stop, revoke and run history reachable. Distinguish in-memory rollback from effects that cannot be undone. Test lower-only pins, denied operations, cancellation before approval, late replies, and revocation between steps. Document which checks still run to completion.

## Visual findings to attach to existing work

| Scene | What the image establishes | Change and acceptance |
| --- | --- | --- |
| [First run](frames/confirm-first-run-3-960.png) | Board previews, counts, recency, selection and the next action fit in 960 px. | O2b and O3c should retain this hierarchy. Prove an empty list, missing libraries, a moved recent file and keyboard-only open. |
| [Board sync in split view](frames/workspace-sync-split-960.png) | C2's old and new footprints, heading and Options button are clipped. The empty inspector still takes 272 px. | W5B and U5 should borrow the inspector for the diff or stack the action row. Both footprints and the pin warning must be readable before updating. |
| [Stale proposal](frames/agent-bar-waiting-stale-960.png) | Two dismiss controls compete with a working indicator and clipped reason. | A7d should show one stale state, what changed and one way to refresh or dismiss. A stale change cannot be applied by keyboard. |
| [Schematic checks](frames/sheet-markers-errors-960.png) | Search overlaps Symbol, Run ERC overflows, the first row is hard to identify and the summary reads “1 errors”. | U4d, U3 and U5 should collapse inactive navigation first, lead with the item and cause, and link directly to the pin. |
| Footprint viewer at [960](frames/footprint-viewer-960.png) and [1440](frames/confirm-footprint-viewer-1440.png) | The second pad is cut off at 960, along with text and the dimension. The large view shows both pads. | Recheck U4b with U4f and U5. Fit after final layout, bound the description, and keep the decision controls outside it. Both pads and dimensions must fit at first paint and after resize. |
| [Recovery without a project](frames/recover-unsaved-newer-files-960.png) vs [with a project](frames/confirm-recover-unsaved-newer-files-960.png) | The first is a welcome screen. A valid PNG is insufficient evidence of the recovery state. | L3 should associate each scene with its fixture and assert an expected dialog, selected object or status before image comparison. |

Also inspect the age of check counts outside the checks panel, the difference between warnings and errors before plotting, the reason BOM generation needs annotation, and netclass rows under the footer. These are visual follow-ups. I did not establish that the underlying actions malfunction. Keep the compact routing HUD, searchable shortcuts and the first-run board preview as reference cases.

## Speed and token measurements

I timed the stdio round trip from writing each request to its response by ID on an arm64 Mac. These are diagnostics from a shared debug build under load. For each project I initialized five fresh server processes and timed the first `open` in each. Filesystem cache was uncontrolled. A sixth session repeated the open and a U1 lookup five times. This excludes process startup and all desktop drawing.

| Project | Five first opens in ms | Median | Warm U1 lookup median |
| --- | --- | ---: | ---: |
| ecc83-pp | 144.7, 138.6, 123.2, 195.0, 234.1 | 144.7 | 23.99 |
| StickHub | 460.5, 254.7, 252.7, 324.1, 305.2 | 305.2 | 25.49 |
| interf_u | 599.7, 267.0, 261.1, 329.8, 340.0 | 329.8 | 24.01 |
| video | 1902.9, 1803.5, 1193.1, 1029.0, 1066.6 | 1193.1 | 25.19 |

On StickHub, 31 requests each gave the following median and nearest-rank p95 in milliseconds.

| Request | Median | p95 |
| --- | ---: | ---: |
| MCP ping | 0.17 | 2.43 |
| `do` returning 1 | 24.87 | 27.97 |
| `search` for “move capacitor” | 25.29 | 53.77 |

The [worker loop](../../../crates/cli/src/mcp.rs#L223) waits up to 20 ms for input while a worker runs. Completion need not wake it immediately. Measure dispatch, actual work and reply separately. Test an explicit completion wakeup against the same workload and protect progress, cancellation and EOF. Saving 20 ms across 191 calls would remove only 3.82 seconds. Reducing repeated design checks and agent turns matters more on long jobs.

### What the context buys

Counts use local `o200k_base` on text, not provider invoices. The default startup text passed `agent-text` at 2,499 instruction bytes and 4,487 tool-list bytes. That is about 687 + 1,102 tokens and 14 bytes of headroom under 7,000. Keep new examples in targeted help.

| StickHub request | Response text tokens | What it contains |
| --- | ---: | --- |
| First open | 310 | Project digest |
| Open again with U1 focus | 1,423 | Rich local context, useful when investigating |
| Project U1 to ref, x, y, side | 21 | One compact row |
| Read U1 pads | 1,020 | 48 pads |
| C* default vs ref, x, y only | 833 vs 614 | 38 parts with different columns |
| All tracks | 1,955 | Partial result with a request to slice in the script |

**Matched task.** For U1 return reference, position, side, pad 1–2 gap and applicable rule. I alternated the order of the two strategies over 12 pairs in one session. The values agreed at `U1, 150.75, 98.75, back, 0.2, 0.15`. Distances are in mm.

| Strategy | Compact request params | Reply text | Median elapsed |
| --- | ---: | ---: | ---: |
| Project position, then measure | 34 + 38 | 16 + 12 | 184.10 ms total |
| One script | 58 | 24 | 171.55 ms |

```js
const p=kelvin.find("U1")[0],g=kelvin.measure("U1.1","U1.2");return [p.ref,p.x,p.y,p.side,g.gap_mm,g.rule_mm]
```

The combined task used 82 versus 100 tokens across parameters and replies, excluding protocol envelopes, reasoning, images and cache effects. This is one useful example for discovery. The timing spread does not establish a general speedup.

### What the older evidence says

* The [agent tuning run](../../ax/release-0.2.0.md) on `80eadc5d8` passed 34/36 checks against 36/36. Median total tokens were 3,396,561 against 2,349,579 (1.45×), cost-weighted usage 1.12× and calls 191 against 90 (2.12×). Task 6, differential pairs, consumed 37 calls versus 17. Both failures were task 7, layer pictures. These tasks were exposed during tuning. The shared machine invalidates wall-time comparisons. Use these traces for debugging only.
* The [job scoreboard](../../speed/scoreboard.md) used one timed run per side on 30 November with six compiler processes present. Headless job throughput and desktop interaction are different measures. [The app run](../../speed/scoreboard-app.md) on 29 November reported 7,919.8 ms median to first frame on Jetson across five runs with 15 compiler processes. The README's 2.8 ms median CPU frame time does not measure GPU presentation.
* [The older Jetson memory breakdown](../../progress/v02-smooth.md#memory-at-rest-where-22-gb-goes-and-the-floor) recorded 2,157 MB of footprint, including a 502 MB coverage array and 196 MB of CPU scene data. These caches speed up layer changes and incremental edits. Measure the interaction tradeoff before cutting either.
* [The live router record](../../progress/release-exec.md) at `3f05ae342` holds R-2 batch 5. Two VME rows added length errors. Thor timed out with a new dangling-via warning. Mixer retained two thermal errors. Zero overclaims in eight rows is useful but insufficient. Byte0 reached 2/9 connections against a target of 6. StickHub stamping took 201 seconds under contention against a 3 second target. Stop on `onair.cancel2000` took 24,513 ms with 11 connections retained. R-2 already owns these failures.

## Release evidence and repeatability

**Snapshot.** Source at `58487a06a` on `v02`, execution log refreshed through `0fbda8bb9`. Only the log and three platform release scripts changed between these revisions. I used isolated copies of already-built debug binaries to avoid disrupting the active release. Their SHA-256 hashes identify these observations. They are not attestations to a specific source revision.

| Binary | SHA-256 |
| --- | --- |
| Mac kelvin 0.2.0 | `2677c9bb1392ba2b3cdb7df672ffa12e9471f17154432ab56df3315d4bc73cbe` |
| Mac xtask | `71baba2247b26eb209a4f7d1e53cf0c3384056c3c0efa308d490fb41f4bb0f3a` |
| Windows kelvin-app, DX12, Intel UHD 770 | `c6156c067b3253eb2016e4a9211e17427a5eb65f4ca89e7f166d6d8e72da05e6` |

**Replay.** Set `KELVIN_BIN` and `XTASK_BIN` to local binaries and use the project's stock library and scratch environment. The [Python script](replay.py) uses only the standard library, generates its own temporary projects, copies StickHub design files and removes only its own directory. The optional xtask argument exercises synthetic records without a model or network. No live project is a test target.

```sh
python3 docs/audit/2026-12-12/replay.py \
  --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" \
  --stickhub "$KELVIN_REF/kicad/demos/stickhub"
```

[Recorded output](replay.txt) · Exit 1 as expected on this build. Three controls passed. Fourteen checks failed across recovery (2), creation preview (3), queries (3), archive verification (1) and claim validation (5). Several share one cause. This is a targeted reproduction set, not a defect rate. A first replay hit a 120 s fab timeout on the occupied host. With a longer timeout the complete replay took 238 seconds. Re-run against the exact candidate before closing anything.

**Repository checks.** Fresh zero-problem results for `comments`, `kicad-cli-check`, `test-bar`, `dead-pub`, `file-size`, `dup-fn`, `swallow`, `theme-check` and `empty-hint`. `agent-text --kelvin "$KELVIN_BIN"` passed. A bare invocation attempted Cargo in the isolated home and failed because it had no default toolchain. The explicit binary avoids this. I did not build Rust or rerun the full suite, font oracle, corpus gates or package checks. The [release log](../../progress/release-exec.md) records the prior suite at `a88102c63` with zero failures, including 2,664 engine and 1,104 app plus nine app library tests.

**Release procedure gaps.** [L3](../../plans/2026-12-09-release/L3-release-gate.md) G2 compares raw grep output to 84. That command now finds 281 lines. Only 266 begin with the attribute after indentation, including 222 designated for [release tests](../../../xtask/src/release_tests.rs), 13 generator cases and 31 others. Scan by reason and record selected versus actually run. G5's ten `unverified:` hits include historical prose and repeated rows as well as actual device and performance gaps. Resolve each by row. G7 needs fixtures. G10 needs reconciliation with [the single-campaign rule](../../plans/2026-12-09-release/EXECUTION.md#5-the-agent-benchmark-runs-once) and its missing original transcripts. The [package rehearsal](../../release/0.2.0.md) explicitly did not open real windows.

### Snapshot inventory

I inspected 36 Windows app PNGs, three U1 images and six further MCP renders of the routing fixtures. [Selected originals](frames/) retain the decision-critical pairs. Use a scratch copy of `pic_programmer.kicad_pro` except for welcome, first run and the explicit empty control. The scene command is `kelvin-app --scene NAME --size WxH --scale 1 --at 2 --snap OUT.png [PROJECT]`. The first pass used the default scale (2) and `--at 1`.

| Pass | 1440×900 | 960×640 |
| --- | --- | --- |
| Default scale, 16 | default, workspace-split, checks-stale, palette-key-search, first-run-2, welcome, agent-ghost-dark | workspace-sync-split, checks-drc-selected, agent-ghost, agent-bar-waiting-stale, first-run-1, inspect-track-edit, palette-empty, route-tool, sheet-markers-errors |
| Scale 1, 15 | agent-ghost, first-run-3, 3d-front, plugin-fab-written | agent-ghost-dark, workspace-sync-split, sheet-markers-errors, agent-bar-waiting-stale, checks-stale, recover-unsaved-newer-files without project, plot-board-drc, bom-dialog-unannotated, footprint-viewer, symbol-properties, board-setup-netclasses |
| Confirmation, 5 | footprint-viewer, board-setup-netclasses | recover-unsaved-newer-files with project, agent-ghost, first-run-3 |

The U1 pictures used default focus, B.Cu with a box, and full B.Cu. The direct, detour and far fixtures each used both the default view and isolated copper layers. The first attempt at first-run-3 produced no PNG. Two later renders worked. The Windows binary did not recognize `route-autoroute-failed` although [the source](../../../crates/app/src/shell/scene_table.rs#L624) lists it. Treat every screenshot as a reason to recheck the current integrated build.
