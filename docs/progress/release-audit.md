# Release audit (started 2026-12-09)

The owner's order: scope everything that must be built before the first release (UI, UX, onboarding, autorouter, agent experience, bugs, and what the software could do for the user unasked), as a deep plan that cheaper agents carry out (Sonnet 5.5, Muse Ember 1.1; Neon through Factory Droid for the autorouter only). The audit is shown to the owner as one visual page that holds every finding.

## Where things are

- Frozen code for every scout: worktree `~/Honey/kelvin-wt/audit` at `98a8c364c`. The plan writers re-anchor each finding on the live `v02` tree.
- All audit output: `~/kelvin-build/audit/` (outside the repository). Scout rules: `SCOUT-BRIEF.md`. Neon's brief: `NEON-ROUTER-BRIEF.md` plus `router-user-feedback.md`. Plan writers' rules: `PLAN-BRIEF.md`.
- Findings as data: `python3 ~/kelvin-build/audit/build/parse.py` writes `build/findings.json` (683 findings on 2026-12-09) and `build/screens.json` (1,182 screens with grades).
- Release build of the frozen commit: `~/kelvin-build/target-install/release/kelvin` and `kelvin-app`.
- Headless screens: wrapper `~/kelvin-build/audit/kapp` (refuses any run that could open a window), `ui/snap-scene.sh`, all scenes in `ui/snaps/light/`.
- Real agent jobs: `~/kelvin-build/audit/ax-runs/j1` (design from a spec), `j2` (route a stripped board), `j3` (review); the orchestrator's reading is `ax-transcripts.md`.
- The plan: `docs/plans/2026-12-09-release/` (one file per work package, one `_index-<writer>.tsv` per writer).

## The owner's rulings during the audit

- Do not drive Kelvin's window on the MacBook. Screens are judged from headless snapshots: Ember examines every screen, the orchestrator examines a sample and reviews everything only if Ember missed substantial faults. Result: 26 screens sampled across the eight batches; Ember's judgement held; two pervasive faults that no examiner reported (checkbox and radio drawn alike, side panels cover the canvas) went to the consolidator.
- Ember gets real work, not only mechanical sweeps.
- The autorouter spec must cover everything autorouters get wrong on every class of board, not only the one engineer's quote ("don't overfit").
- Find what hardware people do repeatedly that the software could do for them (`friction-research.md`).
- Decisions of 2026-12-09 16:50 on the nine proposals (numbers as shown to the owner):
  - 5, KiCad habits by default (keys, mouse, colours carried over): yes ("for 5. yes sure").
  - 6, plugin safety (a project's plugins ask for trust before they run): yes ("for plugin safety sure").
  - 7, autorouter in the first release: stages A and B ("i think we should go with A+B maybe?"). Stage A is S1 to S3 of `router-spec.md` (correct, fast, measured). Stage B is S4, S5, S9, S10, S11a (intent, planes and power, optimiser, trust and local repair, the panel and the agent job verbs). Neon's review round (section 10.3 of `router-spec.md`) narrowed what stage B may promise: whole boards only for small and medium two-layer boards (ecc83, sonde, pic_programmer at 100 % in 5 s or less), plus partial routing on any board. Dense two-layer SMD (StickHub, multichannel_mixer) and every four-layer whole board need the global router and are stage C (S6a to S6c, S7a to S7c, S8, S11b, the blind human gate). The owner was told "simple four-layer" before this correction. The owner said "maybe": confirm once after Neon's review round.
  - 9, convenience in the first release (fab hand-off finished, checks before any export): yes ("for 9. sure").
  - Open: 1 window layout, 2 docked Checks, 3 several windows, 4 first-run redesign, 8 the 0.42x claim. Sketches of 1 to 4 and the agent numbers were shown at about 16:52.
- Mockups of the proposed layout, 2026-12-09 (after the owner called the first wireframe "sloppy"): `~/kelvin-build/audit/build/mock/` (`build.py` and `extras.py` write `main.html`, `first.html`, `windows.html`; pictures in `out/`). They are built from the app's own fonts, colour tokens, icon paths and engine renders of pic_programmer. The design they show, which W1A, W3A and W3B must be brought in line with once the owner approves: full-height docked sidebar with the traffic lights on it, one 52 pt title bar (title, editor switch centred in the window, search, Checks toggle, inspector toggle), the tool strip as the only floating element (top centre of the canvas, active tool underlined in the active layer's colour), a bottom dock between the side panels with the tabs Checks and Autoroute, a 26 pt readout rail (grid, zoom, coordinates, layer, last action with undo, save state), docked inspector on the right. W1A's 44 pt docked tool row is dropped in this design. Motion: panels and the board refit move together (240 ms drawer curve, pointer only; a keyboard toggle is instant), row hover is one gliding highlight at 80 ms, segmented thumbs 160 ms, press scale 0.97, tooltips 450 ms first then instant.
- Mac study behind it: macOS 27 put sidebars back flush to the window edge and gave toolbars backgrounds again after macOS 26's floating glass; Figma made its floating panels fixed again for people who work in it all day. Both point to docked panels.
- Agent track, owner's order of 2026-12-09: "making it AS good for agents as possible. on every single part ... a BIG thing". Plan writer A+ started (coverage matrix `AG0-agent-coverage.md`, packages `A6...`, index `_index-A2.tsv`). Writer C finished (`C0` to `C6`, `_index-C.tsv`).
- Owner rulings of 2026-12-09 17:14 to 17:25:
  - The mockup layout is approved ("looks good that"), and its quality is the bar for the whole app ("that level of quality though, should be throughout the whole app, not just in a few places"). Writer U was told; writer W-rev rewrites W1A, W3A, W3B, W4A to the mockup.
  - Separate windows per editor are rejected as the default ("either you can just split screen or choose schematic/3d in the main working view ... sure you can have a way to pop it out, but by default u can split screen"). W2A, W2B, W2C are replaced by a split-view track (writer W-rev); pop-out is optional and later.
  - Onboarding: direction accepted, the picture "should obv be more polished". The orchestrator redoes it.
  - No benchmark run now. `bench-ax` runs `claude -p` on the subscription login (transcripts say `apiKeySource: none`). Last night's 163 transcripts are copied from `C:/kelvin-build/tmp-v02-bench/runs` to `~/kelvin-build/audit/bench-runs/`; writer A+ mines them.
  - README and site numbers stay as they are until the plan is executed and 0.2.0 is released.
  - **No execution.** The owner at 17:25: "you won't start execution. stop when plan is fully made." This thread ends when every writer has reported, the indexes are merged into one ordered plan, and the plan is shown. Start no implementation lane.
  - Router stages A and B are taken as confirmed (the owner raised no objection to the corrected scope twice).
- Child agents running at 17:17: this thread's writers U, A+, W-rev; eight gardening lanes of the thread "v0.2 Quality and Architecture Audit". Eleven of fifteen.
- The owner wants reports at middle density: the first pages were "very information dense", the short list was "dumbed down way too much".
- The Mac mini's remote driver cannot send input (no Accessibility grant), and a macOS prompt for `cua-spacesd` and the Documents folder is open on its screen: the owner must dismiss it.

## Seen by the orchestrator on the real window (before the owner stopped GUI use)

- The macOS menu bar holds only Kelvin, Edit, Window.
- The macOS accessibility tree looked empty (title-bar buttons only). Plan writer W checked: Rune ships AccessKit, the in-process probe `scripts/mac-ax-probe.sh` answers 114 elements; what was seen is AccessKit's first-query placeholder through a driver. Not a finding.
- On a fresh profile the three appearance cards of the first-run screen are blank grey; the headless scene shows board previews.

## Reports (all under `~/kelvin-build/audit/`)

| Report | By | State |
| --- | --- | --- |
| `router-state.md` (15 findings), `bugs-shell-core.md` (20), `bugs-tools.md` (9), `bugs-engine-lifecycle.md` (10), `bugs-engine-edit.md` (15), `bugs-engine-edit-2.md` (12), `bugs-ax.md` (19), `bugs-panels.md` (18), `kicad-veteran.md` (13 and a 263-row hotkey table), `known-open.md` (110 rows), `ax-research.md` (64 sources), `onboarding-research.md` (49 sources) | Sonnet | done |
| `command-inventory.md` (1,135 commands), `copy-sweep.md` (292 rows), `bugs-dialogs.md` (14), `bugs-plugins-render.md` (26, one S0), `ui/findings/b0.md` … `b7.md` (509 screen findings) | Ember | done |
| `ax-transcripts.md` (16 items from three real jobs) | orchestrator | done |
| `router-spec.md`, `router-evidence.md` | Neon | running |
| `friction-research.md` | Sonnet | running |
| `ui-themes.md`, `build/ui-themes.json` (509 screen findings into root themes) | Sonnet | running |

Checks of the scouts by the orchestrator: 7 of 7 sampled Sonnet S1 findings and 4 of 4 Ember code findings hold in the code (SHELL-01, SHELL-02, SHELL-04, VET-01, AX-02, PANEL-01, TOOL-01, ROUTE-02, DLG-01, DLG-02, DLG-04, PLUG-01).

## Plan writers (Sonnet, started 2026-12-09)

| Writer | Packages |
| --- | --- |
| S-a | S1 files on disk, S2 crash containment |
| S-b | S3 plugins and IPC API, S4 engine bounds, S5 dialogs |
| W | W1 macOS chrome, W2 multiple windows, W3 docked panels and Checks, W4 feedback |
| T | T1 canvas tools, T2 keys and mouse, T3 command repairs, T4 where things are |
| A (done 16:53, 13 packages, `_index-A.tsv`) | A1 benchmark, A2 surface defects, A3 verbs, A4 long jobs, A5 always-on text. Sample check by the orchestrator: `Job::default()` at `pcb_route_auto.rs:486` and the benchmark parts in `do_tool.rs:18-22` hold. Dropped: AXT-05 (already refused with an `mm()` hint), AXT-07 (output exists, `do` hides it), AXT-13 (grader environment). |
| O | O1 to O3 first run, L1 to L3 launch ledger |
| R0 (done before 16:50, 5 packages, `_index-R0.tsv`) | R0a to R0e autorouter defects that do not wait. Open overlap: R0d's whole-board mode against `R1-S2a`; R1 was told to own the harness, R0d is edited after R1 reports. |
| U (running) | screens: design-system components, dialog shell, copy, D-grade screens, scene harness; needs `ui-themes.md` |
| C (running) | convenience; needs `friction-research.md` |
| R1 (done 17:20, 33 packages, `_index-R1.tsv`; absorbs R0d steps 1 to 6; nine conflicts between its five agent verbs and A4b listed in `R1-S11a`) | the new autorouter; needs Neon's spec |

- Neon's review round 1 is in `router-spec.md` section 10 and `router-evidence.md` section 7 (received 2026-12-09, after 16:53). New defect D13, confirmed by the orchestrator in `crates/engine/src/router/pns_kicad_iface/commit.rs:103-109`: any `.kicad_dru` rule forces a full world rebuild per accepted connection (169 to 191 ms per connection on jetson and vme-wren). R1 was told to put it in S1.

## State at 2026-12-09 17:29 (read by `date`)

- **Writers:** U done (45 packages, `_index-U.tsv`, `U-screens-map.tsv`). C done. A+ (A6 to A9, `AG0-agent-coverage.md`) and W-rev (W1D, W3D, revised W3A and W3B, the split-view track in place of W2) are still writing. Do not merge before both have reported.
- **Overlaps settled:** R0d now does steps 7 to 9 only and depends on R1-S2a (the harness); `_index-R0.tsv` is updated. The nine conflicts of R1-S11a stand as R1 wrote them (one job mechanism, A4b's); the ruling is in `R1-S11a-agent-contract.md`.
- **First run, redone (the owner: "onboarding, should obv be more polished"):** it is a state of the main window. The user's board is on the canvas, a 420 pt panel on the left carries "We found your KiCad.", the ledger, the AI question, the last boards and Open. Pictures `docs/plans/2026-12-09-release/mockups/first-run.jpg` and `first-run-opened.png`; the live mockup is `mockups/build.py` (writes `onboard.html`). The ruling section is in `O2a-the-first-screen.md`.
- **The AI question (the owner, 17:27):** "dont remove the agent part ... first do you want AI integrated? yes add mcp to all agents you can find, and no i dont want ai to be part of it at all, in that case we just turn off mcp and hide agent bar". Written into O2a and O3b, and a new package `O3d-the-ai-switch.md`. My default, open to the owner: "Use AI agents" is selected when the screen opens.
- **Handoff (the owner, 17:27):** "i will start another session when we're fully ready to start execution ... use the skill handoff FULLY, i want the most detailed handoff for the next session so it knows the goals, it knows the full plan, it knows the UI etc." Written at the end, after the merge.
- **Inside the repository now:** the audit reports are copied to `docs/audit/2026-12-09/` (26 files, with `ui-findings/b0..b7.md`); the mockup sources and pictures are in `docs/plans/2026-12-09-release/mockups/`. After the last writer reports, rewrite the packages' paths `~/kelvin-build/audit/...` to these folders. The 394 MB of audit snapshots stay in `~/kelvin-build/audit/ui/snaps` on the MacBook.
- **Merge tool:** the script that reads every `_index-*.tsv`, checks for packages without an index row, unknown dependencies and cycles, and computes the waves is in the session scratchpad (`merge.py`); a test run at 17:29 read 154 packages with no cycle.

## Remaining

1. Read each writer's packages when they land; check a sample of anchors and the design decisions; send fixes back.
2. Start writers U, C and R1+ when their inputs land.
3. Read and challenge Neon's spec.
4. Merge the `_index-*.tsv` files into `docs/plans/2026-12-09-release/README.md`: order, dependencies, waves, owner decisions.
5. Copy the reports into `docs/audit/2026-12-09/` so the packages' references resolve inside the repository.
6. Build the visual page from `build/*.json` and show it to the owner.
7. Remove the worktree `~/Honey/kelvin-wt/audit` and the snapshot folders when the owner has seen the page.

## Final state, 2026-12-09 17:41 (read by `date`): the plan is complete, nothing is started

- All eleven plan writers reported. The plan is merged: `docs/plans/2026-12-09-release/README.md` and `owner-decisions.md`, generated by `~/kelvin-build/audit/build/merge.py`. 175 packages (165 in the release, 10 after it), 14 dependency levels, no cycle.
- **The handoff for the session that carries the plan out: `~/kelvin-build/audit/HANDOFF-release-0.2.0.md`** (a copy is in the macOS temporary folder as `kelvin-handoff-release-0.2.0.md`). Start there.
- The first run is three steps inside the main window with the AI question (the owner: "there can be more than 1 screen ... dont squeeze down onboarding"); the earlier one-screen entry above is superseded. Pictures `mockups/first-run-1.png`, `-2.png`, `-2no.png`, `-3.png`, `-opened.png`; ruling in `O2a-the-first-screen.md`; the AI switch is `O3d-the-ai-switch.md`.
- Track W is revised to the approved layout; W2A to W2C are deleted; split view is W5A to W5C; W5D (pop-out) is after the release.
- Orchestrator rulings in this last stretch: R0e does not wait for A5; index rows of A7c, A7d, R0c and R1-S6b brought in line with their headers; eleven U packages carry a note on the words the window revision changed.
- Nothing is committed. No lane was started. Remaining housekeeping for the next session: the worktree `~/Honey/kelvin-wt/audit`, the 394 MB of snapshots in `~/kelvin-build/audit/ui/snaps`, the macOS permission prompt on the Mac mini.

## Staffing ruling, 2026-12-09 18:09 (read by `date`)

The owner, after seeing the plan: "i think you can give more to ember. you've overdoing sonnet ... you do 3 sonnets that control like however many embers ... we have unlimited ember, so use it AS MUCH as you want. maybe for something complex like new autorouter it makes a bit more sense to have slightly more sonnet work."

- In the release Ember now builds 135 packages, Sonnet 29 (13 foundations and boundaries, 16 router core), the owner 1. Thirteen groups, one Sonnet lead each, who briefs and reviews the Ember lanes. Written into every package header, the index rows, `_staffing.tsv` and the README section "How the work is staffed". Tools: `~/kelvin-build/audit/build/staffing.py`, then `merge.py`.
- `AGENTS.md` is not edited (the gardening orchestrator commits on this branch); the handoff's section 4a tells the next session to add the ruling there first, and to confirm that the cap of fifteen counts leads and not Ember lanes.
- Shown to the owner: one page with the concerns and their fixes, who does what, and all 175 packages (`~/kelvin-build/audit/build/plan-onepage.html`).

## Efficiency rulings, 2026-12-09 18:22 (read by `date`)

The owner: not every lane needs a build; a bigger build after many small things are merged; no "excessive dredge slop" (pointless builds, tests, repeated work); Ember slightly below par is fine, the final quality pass over all 165 happens in this thread after everything is merged; Ember lanes are unlimited, but subagents are not to be overused; the agent benchmark runs once, after all changes; the Windows PC will have about 100 GB on drive C and can run up to four builds; `AGENTS.md` is not edited, because free Ember lasts only about a week.

- Written as `docs/plans/2026-12-09-release/EXECUTION.md` (build seats, what a lane, a lead and the orchestrator run, long gates once, the one benchmark campaign, the router measured three times, the record `done/<id>.md`, light reviews now and the full review here at the end, agent rules, the Ember week, the day 0 checklist).
- Override notes in A1a, A1b, A5, A7a, A9a, A9b, A9c, A9d (no paid agent run), R1-S2a, R1-gate, R0d (three router measurements), U0a (the full scene sweep is rare).
- README regenerated: "How the work is staffed" and "How to carry it out" point to EXECUTION.md. The handoff's sections 1, 4a, 7 and 10 are brought in line; its earlier instruction to edit `AGENTS.md` is removed.
- The post on subagents by poteto that the owner named was not found on her blog; her `pstack` rules were used. Ask the owner for the link.
- **When the owner returns here after execution:** go through all 165 records in `done/` and their diffs, render every changed screen, list what is below the bar.

- 2026-12-09, later: the owner tightened the lane rule ("like only if a lane NEEDS to build, it does"). EXECUTION.md section 4 now makes "a lane runs nothing, its batch is built once" the default, with four cases in which a lane takes a seat; the batch renders the changed scenes. README, handoff and memory updated.

## Machines and seats, 2026-12-09 18:43 (read by `date`)

The owner: agents may run on the Mac mini and the Windows PC as well as the MacBook Pro; builds may run on the MacBook Pro too ("technically 5 seats"); the plan will finish well before the free Ember week ends; the owner will approve the benchmark when it is due; the PC build script may be edited after the gardener is done.

- Muse Code 1.4.28 installed on the Mac mini (`~/.local/bin/muse`) and inside WSL Ubuntu on the PC (no Windows build exists). Device-code sign-ins were started on both and the links given to the owner. T3 on the mini lists the Muse provider as disabled. The PC's T3 link expired on 2026-12-03; a renewal card was sent.
- `~/kelvin-build/pc-sh.seat` written: `pc-sh` plus `PC_SEAT`. A read-only peek without `PC_SEAT` behaves as before; no seat build has run. The live `pc-sh` is untouched: five gardening lanes held locks at 18:42 (slop-b, tc-eng2, tc-eng3, tc-rest, v02m).
- EXECUTION.md: section 3 has five seats, the rule that a seat does not compile the same code twice, and the table "Where the agents run"; section 10 no longer asks for the end of the Ember week; section 11 asks two questions. README and handoff brought in line.
- Drive C of the PC: 65 GB free at 18:42. MacBook Pro: 13 GB free. Mac mini: 11 GB free, 16 GB memory.
- After 18:45: the owner approved both sign-ins (`muse login` reported "Model API access verified" on the mini and in WSL). The mini's T3 now lists `muse-ember-1.1` as able to run a child task. The owner got the PC's address (`https://mmhv.tail59dec9.ts.net`) and a 20-minute pairing code for the link card; whether the link was renewed is not yet seen here. `muse usage` prints "No subscription allowance (no_allowance)" on all three machines, the MacBook included, where Ember lanes run today; it does not show the free period.
- 18:51 (read by `date`): the owner renewed the PC link. Smoke tests from this thread: `muse-ember-1.1` on the Mac mini ran and answered; on the PC it failed with "invalid session/start workspaceRoot: expected an absolute path" (Windows path into the Linux program in WSL). The `muse.exe` forwarder and the provider entry on the PC were removed; the WSL install and sign-in remain. Neither the mini nor the PC has a Kelvin project in T3.
- 18:55 (read by `date`): the owner asked whether the admin is finished and will restart all machines first. Backup `~/kelvin-build/audit/plan-backup-20261209-1855.tgz` made and copied to the mini. Five gardening builds still hold the PC (slop-b, tc-eng2, tc-eng3, tc-rest, v02m); drive C fell from 65 GB to 49 GB free between 18:42 and 18:55. The first-run choices are recorded as accepted ("everything else sgtm").
