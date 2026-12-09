# Kelvin 0.2.0 release plan

Written 2026-12-09 from the release audit. **No package of this plan has been started.** The owner's order was "you won't start execution. stop when plan is fully made"; execution starts in a new session, from this file and from the handoff named in `docs/progress/release-audit.md`.

This file is generated from the `_index-*.tsv` files by `~/kelvin-build/audit/build/merge.py` (the text above the tables is `readme-head.md` beside it). After a package or an index changes, run the script again; do not edit the tables by hand.

## What the plan is for

The owner's goal: everything that must be true before the first public release, 0.2.0, written so that cheaper agents can build it and the orchestrator only reviews. In the owner's words: the app must be "software that feels good to use", the approved window's quality "should be throughout the whole app, not just in a few places", agents must get a product that is "AS good for agents as possible, on every single part ... a BIG thing", and the autorouter ships stages A and B.

The plan has 175 work packages in ten tracks. Each package is one file in this folder with the same sections: a header table (executor, reviewer, size, dependencies, files owned and shared), Outcome, Findings covered, How the code works today, Work in order, Proof, Out of scope, Owner decisions, Dropped. A package is written so that its executor needs nothing but the package, the repository and the files it names.

| Track | What | Packages | Built by Sonnet | Built by Ember | Sizes |
| --- | --- | --- | --- | --- | --- |
| S | Safety of the user's work | 19 | 2 | 17 | 9 M, 10 L |
| W | Window and shell | 14 | 3 | 11 | 6 M, 7 L, 1 XL |
| T | Tools, keys and commands | 12 | 1 | 11 | 8 S, 4 M |
| U | Screens | 45 | 2 | 43 | 5 S, 29 M, 11 L |
| O | First run | 7 | 1 | 6 | 4 M, 3 L |
| C | Convenience | 6 | 0 | 6 | 5 M, 1 L |
| A | Agents | 31 | 5 | 26 | 2 S, 21 M, 8 L |
| R0 | Autorouter: defects that do not wait | 5 | 2 | 3 | 1 S, 2 M, 2 L |
| R1 | Autorouter: the new core | 33 | 23 | 10 | 5 S, 22 M, 6 L |
| L | Launch ledger | 3 | 0 | 2 | 1 S, 1 M, 1 L |

## How the work is staffed

The owner's ruling of 2026-12-09, after the first version of this plan gave 103 packages to Sonnet: "i think you can give more to ember. you've overdoing sonnet ... you do 3 sonnets that control like however many embers to do the job ... ember is quite capable mind you. its just sliiightly worse than sonnet ... we have unlimited ember, so use it AS MUCH as you want. maybe for something complex like new autorouter it makes a bit more sense to have slightly more sonnet work. but like everything else following strict standards and given proper design and what the goal is ember should be able to execute."

So: **of the 165 packages in the release, Ember builds 135, Sonnet builds 29 and the owner does 1** (L2, the checks that need a person). The 10 packages after the release keep their first assignment and are staffed again when they are scheduled. The work is organised in 13 groups. Each group has one Sonnet lead.

| Group | What | Packages | Built by Ember | Built by Sonnet |
| --- | --- | --- | --- | --- |
| S-1 | Files on disk and crashes | 7 | 6 | [S1a](S1a-disk-stamps-and-project-lock.md) |
| S-2 | Plugins, API and bad input | 12 | 11 | [S3a](S3a-plugin-trust-and-sandbox.md) |
| W | The window | 13 | 11 | [W1A](W1A-title-bar-and-frame.md) [W5A](W5A-split-view-model.md) |
| T-C | Tools, keys, convenience | 18 | 17 | [T1a](T1a-tool-lifecycle.md) |
| U-1 | Screens: the reference, scenes, dialogs | 11 | 9 | [U0f](U0f-design-bar-measured.md) [U1a](U1a-dialog-shell.md) |
| U-2 | Screens: shared parts, copy, themes | 16 | 16 | none |
| U-3 | Screens: every editor | 18 | 18 | none |
| O-L | First run and launch | 9 | 8 | [O1](O1-find-and-carry-over-kicad.md) |
| A-1 | Agents: the benchmark and review | 6 | 5 | [A1a](A1a-honest-benchmark.md) |
| A-2 | Agents: the tool surface | 15 | 13 | [A2a](A2a-do-session-save-and-hints.md) [A4b](A4b-long-jobs-and-recovery.md) |
| A-3 | Agents: reach and the agent in the app | 10 | 8 | [A7b](A7b-runs-changes-checkpoints.md) [A7c](A7c-permission-levels.md) |
| R-1 | Autorouter: fixes, results, panel, agent contract | 10 | 6 | [R0a](R0a-router-inputs-and-silent-failures.md) [R0b](R0b-router-result-progress-cancel.md) [R1-S10a](R1-S10a-keep-and-protect.md) [R1-S10b](R1-S10b-local-repair.md) |
| R-2 | Autorouter: the new core, stages A and B | 19 | 7 | [R1-S2a](R1-S2a-whole-board-harness.md) [R1-S2b](R1-S2b-quality-scorer.md) [R1-S1a](R1-S1a-determinism-and-pair-soundness.md) [R1-S1b](R1-S1b-field-probe-and-same-net.md) [R1-S1c](R1-S1c-sizes-by-area.md) [R1-S3a](R1-S3a-tile-cache.md) [R1-S3b](R1-S3b-verify-localisation-and-checkpoints.md) [R1-S3c](R1-S3c-local-check.md) [R1-X1](R1-X1-legalisation-experiments.md) [R1-S4a](R1-S4a-intent-core.md) [R1-S5a](R1-S5a-plane-map-and-pad-to-plane.md) [R1-S9a](R1-S9a-direction-and-geometry.md) |

**What a lead does.** [EXECUTION.md](EXECUTION.md) has the rules; in short:
1. Builds the packages of its group that stay with Sonnet (the last column), first: the rest of the group waits on them anyway.
2. Starts an Ember lane for each package that can finish now, with the package file as the brief. Small packages that share files go to one lane.
3. Answers the lane's questions from the package and the code. It does not write the lane's code.
4. Reads each finished lane's diff and record and opens its snapshots. It does not re-run what the lane ran.
5. Merges ready lanes into the group's integration branch in batches and builds each batch once on the group's seat. A failure goes back to the lane that caused it, with the output.
6. Hands each batch to the orchestrator, which merges it and runs the workspace check and the cheap gates once a day.

**Which packages stay with Sonnet, and why.** Thirteen outside the autorouter, each either a foundation that many packages build on or a boundary where a mistake is expensive: the design reference (U0f, 41 packages build on it), the dialog shell (U1a, 22), the window frame (W1A) and the split-view model (W5A), the tool lifecycle (T1a), the project lock (S1a) and the plugin sandbox (S3a, the one S0 finding), carrying over the user's KiCad (O1), the benchmark that has to be honest (A1a), the agent tool's session and long jobs (A2a, A4b), runs with undo and permission levels (A7b, A7c). In the autorouter, sixteen: the search and geometry core of stages A and B, the benchmark harness and the scorer. Everything else in the router (fixtures, comparisons, diagnostics, the panel, the agent contract, the notes) is Ember's.

**Agents at one time.** Ember lanes are not counted ("unlimited ember is literally unlimited ember"); the 13 Sonnet leads stay under the cap of fifteen. The pace is set by the five build seats (four on the Windows PC, one on the MacBook Pro once it has space), not by the number of lanes, and a lane that would only wait is not started. The free Ember period is about one week from 2026-12-09; `AGENTS.md` is not edited for it, and its own staffing rules apply again when the period ends.

## What the owner decided

| Subject | Decision | Where it is written |
| --- | --- | --- |
| Window layout | Approved: full-height docked sidebar with the traffic lights on it, one 52 pt title bar, the tool strip as the only floating part, docked inspector, a bottom dock with the tabs Checks and Autoroute, a 26 pt readout rail. Pictures: `mockups/window-checks.png`, `window-autoroute.png`, `window-focus.png` | W1A, W1D, W3A, W3B, W3D; measured reference in U0f (`docs/design-bar.md` section 8) |
| Quality bar | The mockup's quality is the bar for every screen of the app | U0f, U0a (the grade scale), every U4 package |
| Editors | No separate window per editor by default. The schematic, the board and the 3D view are chosen in the main window or shown side by side in a split view. Pop-out is optional and later | W5A, W5B, W5C; W2A to W2C are not part of the plan |
| First run | Three steps inside the main window with the user's board on the canvas: "We found your KiCad", "Use AI in Kelvin?", "Open a board". Pictures: `mockups/first-run-1.png`, `-2.png`, `-2no.png`, `-3.png`, `-opened.png` | O1, O2a (the ruling section), O2b |
| AI on or off | The first run asks. Yes: Kelvin adds itself to every agent found. No: no agent bar, no agent command, no listener, nothing written into another program's files; it can be changed later | O2a, O3b, O3d |
| KiCad habits | Keys, mouse and colors come over from KiCad by default | O1, T2a, T2b, T2c |
| Plugin safety | A project's plugins ask for trust before they run | S3a |
| Convenience | The fab hand-off and the checks before any export are in the first release | C0 to C6 |
| Autorouter | Stages A and B ship. A: correct, deterministic, measured, Stop within 200 ms. B: whole boards only for small and medium two-layer boards, and partial routing on any board. Dense two-layer SMD and every four-layer whole board are stage C, which is planned (packages exist) and built after the release unless the owner says otherwise | R0a to R0e, R1 (the stage is the first word of each outcome: [A], [B], [C-later]), R1-gate |
| Agents | Everything in track A, in the order of `AG0-agent-coverage.md` section 8. The benchmark is rebuilt to be honest before any number is quoted again (A1a) | A1a to A9d |
| Benchmark and public numbers | No benchmark run during planning. The README and the site keep their numbers until 0.2.0 is released; then they are updated in one pass from the new benchmark | A1a, A9c, L1, L3 |
| Speed and waste | Builds are pooled in five seats, agents are spread over the MacBook Pro, the Mac mini and (last) the Windows PC, a lane builds only if it needs to, batches are built once, long gates and the agent benchmark run once at the end | [EXECUTION.md](EXECUTION.md) |
| Quality | Ember slightly below par is accepted while building; when all packages are merged, the audit thread reviews every one of them | [EXECUTION.md](EXECUTION.md) section 8 |
| Models | Ember 1.1 builds almost everything; a Sonnet 5.5 lead per group briefs and reviews, and builds a short list itself; Neon (through Factory Droid) only for the autorouter, where a package says "Open for Neon" or a lane circles. The orchestrator merges | the section "How the work is staffed"; each package's header |

Every other decision that belongs to the owner is listed with its default in [owner-decisions.md](owner-decisions.md): about 137 decisions in 101 packages. Execution does not wait for them; the default of each applies until the owner says otherwise.

## How to carry it out

**Read [EXECUTION.md](EXECUTION.md) before starting anything.** It holds the owner's rules for doing this fast and without wasted work, and it wins over a package wherever the two disagree about how much to build, test or measure. In short:

1. **Builds are pooled, and a lane builds only if it needs to.** A lane has no build directory and by default runs nothing: it writes the code and its batch is built once. It takes one of the five warm build seats (four on the Windows PC, one on the MacBook Pro) only when it needs the answer to go on (a fix proven by a failure going away, new logic that needs the edit and test loop, types that other lanes of the batch build on, or a failure that came back from a batch).
2. **Batches.** A lead merges four to eight ready lanes into its group's integration branch and builds once. The orchestrator merges batches into `v02` and runs the workspace check and the cheap gates once a day.
3. **Long gates run once, at the end** (the corpus round trip and oracles, the full scene sweep, the router suite on every board), and earlier only for a package whose proof names one, on the files it touches.
4. **The agent benchmark runs once**, after everything is merged, with the owner's yes. No package starts a paid agent while the plan is built.
5. **The router is measured three times:** a baseline at the start, and at the sign-off of stage A and of stage B.
6. **One record per package** in `done/<id>.md`, written by its lane: what ran, what was judged, what it is unsure about.
7. **Reviews are light now and full at the end.** A lead accepts on a passed proof, a screen that meets the design bar and a complete record. When all 165 are merged, the audit thread goes through every one of them for quality.
8. **Two levels of agents only** (orchestrator, lead, lane), the package file is the brief, and work that exists is not redone.

Standing facts: the anchors in the packages are from commit `defff1147` of `v02` (2026-12-09), and the gardening lanes of another thread were changing the same branch, so line numbers will have moved; an executor finds each anchor again by name and stops if the named function is gone. Builds on the Mac only through `~/kelvin-build/lane-cargo` (12 GB floor). No window on the owner's MacBook screen. Commits as the GitHub user `hridaya423`; nothing is pushed unless the owner says so.

## Order

There are 14 dependency levels. A level is not a calendar unit: a package of level 5 can start as soon as its own "After" packages are merged, while a slower chain is still at level 2.

| Level | Packages | By track |
| --- | --- | --- |
| 1 | 22 | **A** [A1a](A1a-honest-benchmark.md) [A2b](A2b-small-surface-defects.md); **O** [O1](O1-find-and-carry-over-kicad.md); **L** [L1](L1-release-hygiene.md); **R1** [R1-S2a](R1-S2a-whole-board-harness.md); **S** [S1a](S1a-disk-stamps-and-project-lock.md) [S1d](S1d-overwriting-renames-and-partial-files.md) [S3a](S3a-plugin-trust-and-sandbox.md) [S3b](S3b-api-server-robustness.md) [S3e](S3e-api-plugin-processes.md) [S3f](S3f-mcp-attached-calls.md) [S4a](S4a-argument-layer-and-coordinate-range.md) [S4c](S4c-rules-from-the-open-design.md) [S5a](S5a-dialog-input-validation.md) [S5b](S5b-dialog-lifecycle.md); **T** [T1a](T1a-tool-lifecycle.md) [T1b](T1b-press-hold-and-delete-tool.md) [T1c](T1c-engine-edit-gaps.md) [T3a](T3a-common-and-viewer-commands.md); **U** [U0f](U0f-design-bar-measured.md); **W** [W1A](W1A-title-bar-and-frame.md) [W3C](W3C-checks-tell-the-truth.md) |
| 2 | 20 | **A** [A1b](A1b-comparison-arms-and-unattended-runs.md) [A2a](A2a-do-session-save-and-hints.md) [A3e](A3e-fab-package-and-cli-name.md) [A7c](A7c-permission-levels.md); **R0** [R0a](R0a-router-inputs-and-silent-failures.md); **R1** [R1-S2b](R1-S2b-quality-scorer.md) [R1-S2c](R1-S2c-synthetic-fixtures.md) [R1-S1d](R1-S1d-keep-the-world-on-rule-boards.md); **S** [S1b](S1b-open-and-recovery.md) [S3c](S3c-api-correctness.md) [S3d](S3d-plugin-run-lifecycle.md) [S4b](S4b-argument-validation-sweep.md) [S4d](S4d-stale-and-wrong-results.md); **T** [T2a](T2a-kicad-symbol-keys-and-veteran-default.md) [T2c](T2c-mouse-trackpad-and-hover.md) [T3b](T3b-board-and-footprint-commands.md); **U** [U0a](U0a-scene-gate-and-grades.md); **W** [W1B](W1B-native-menu-bar.md) [W1D](W1D-window-frame-memory-and-title.md) [W3A](W3A-docked-panels.md) |
| 3 | 22 | **A** [A3a](A3a-new-project-and-outline-edits.md) [A3d](A3d-measure-and-annotated-pictures.md) [A3f](A3f-results-that-say-what-is-left.md) [A8a](A8a-errors-that-teach.md) [A9c](A9c-the-benchmark-as-a-standing-gate.md); **C** [C1](C1-fab-handoff-files.md); **O** [O2a](O2a-the-first-screen.md); **R0** [R0b](R0b-router-result-progress-cancel.md); **R1** [R1-S2d](R1-S2d-head-to-head-and-review-pack.md); **S** [S1c](S1c-app-save-paths.md) [S2a](S2a-panic-containment-on-the-worker.md); **T** [T3c](T3c-schematic-symbol-and-project-commands.md) [T4b](T4b-selection-filter-in-the-dock.md); **U** [U0b](U0b-seeds-git-compare-manager.md) [U0c](U0c-seeds-simulator-3d-machine.md) [U0d](U0d-seeds-sheet-symbol-footprint.md) [U0e](U0e-seeds-board-gerber-rules-plugins.md) [U1a](U1a-dialog-shell.md); **W** [W1C](W1C-open-files-drop-and-quit.md) [W3B](W3B-checks-panel.md) [W3D](W3D-readout-rail.md) [W5A](W5A-split-view-model.md) |
| 4 | 24 | **A** [A3c](A3c-library-schematic-reads-and-discovery.md) [A6a](A6a-plan-steps-for-files-programs-and-git.md) [A6e](A6e-rename-a-net-everywhere.md) [A7a](A7a-the-app-agent-on-the-default-surface.md) [A7b](A7b-runs-changes-checkpoints.md) [A8b](A8b-retry-and-repeat-are-safe.md) [A8d](A8d-document-is-optional.md); **C** [C3](C3-checks-before-export.md); **O** [O2b](O2b-the-first-minute.md); **R0** [R0d](R0d-router-honest-numbers.md) [R0e](R0e-router-result-reaches-agent-cli-user.md); **R1** [R1-S1a](R1-S1a-determinism-and-pair-soundness.md) [R1-gate](R1-gate.md); **S** [S1e](S1e-leaving-cancel-open-and-settings-writes.md); **U** [U1b](U1b-migrate-simple-dialogs.md) [U1e](U1e-one-editor-per-object.md) [U2a](U2a-text-and-paths.md) [U2b](U2b-state-ladder.md) [U2e](U2e-confirm-family.md) [U4a](U4a-canvas-previews-and-handles.md) [U4b](U4b-canvas-text-and-fit.md) [U4j](U4j-vcs-and-compare.md); **W** [W4A](W4A-one-feedback-system.md) [W5B](W5B-split-view-in-the-frame.md) |
| 5 | 26 | **A** [A3b](A3b-netlist-first-build.md) [A6f](A6f-read-the-settings-you-can-set.md) [A7d](A7d-the-run-in-the-app.md); **C** [C2](C2-the-board-starts-right.md) [C6](C6-advice-rows-nobody-runs.md); **O** [O3a](O3a-kicad-words-in-the-palette.md) [O3b](O3b-the-agent-moment.md); **L** [L3](L3-release-gate.md); **R0** [R0c](R0c-router-panel.md); **R1** [R1-S1b](R1-S1b-field-probe-and-same-net.md); **S** [S2b](S2b-other-crash-sites.md); **U** [U1c](U1c-migrate-wide-dialogs.md) [U2i](U2i-truncation-sweep.md) [U2c](U2c-check-radio-switch.md) [U2d](U2d-scroll-cue.md) [U2f](U2f-numbers-units-names.md) [U2g](U2g-progress-and-modes.md) [U2h](U2h-menus-and-toolbars.md) [U2j](U2j-motion-tokens.md) [U4c1](U4c1-board-drawing-and-placing.md) [U4d](U4d-schematic-screens.md) [U4e](U4e-symbol-editor-and-tables.md) [U4f](U4f-footprint-editor.md) [U4o](U4o-project-manager-palette-about.md); **W** [W4B](W4B-migrate-feedback-call-sites.md) [W5C](W5C-split-view-keys-memory-and-probing.md) |
| 6 | 17 | **A** [A4a](A4a-mcp-transport-cancel-progress-annotations.md); **C** [C4](C4-schematic-chores.md); **O** [O3c](O3c-front-door-and-empty-states.md) [O3d](O3d-the-ai-switch.md); **R1** [R1-S1c](R1-S1c-sizes-by-area.md); **T** [T2b](T2b-key-differences-and-mac-keys.md) [T3d](T3d-palette-and-menu-agree.md); **U** [U1d](U1d-dialog-over-dialog.md) [U3a](U3a-copy-table-app.md) [U4c2](U4c2-board-routing-and-tuning.md) [U4c3](U4c3-board-inspector-and-selection.md) [U4h](U4h-viewer-3d.md) [U4i](U4i-simulator.md) [U4k1](U4k1-setup-dialogs.md) [U4l](U4l-preferences.md) [U5](U5-dark-small-wide.md); **W** [W5D](W5D-pop-out-editor-window.md) |
| 7 | 10 | **A** [A4b](A4b-long-jobs-and-recovery.md); **C** [C5](C5-tidy-silkscreen.md); **L** [L2](L2-human-and-real-machine-checks.md); **R1** [R1-S3a](R1-S3a-tile-cache.md) [R1-S4a](R1-S4a-intent-core.md); **T** [T4a](T4a-work-like-kicad.md); **U** [U3e](U3e-copy-table-engine-and-ax.md) [U3d](U3d-platform-key-names.md) [U3c](U3c-display-names-and-errors.md) [U4k2](U4k2-rule-editor.md) |
| 8 | 9 | **A** [A5](A5-always-on-text.md) [A8c](A8c-cursors-and-byte-budgets.md); **R1** [R1-S3b](R1-S3b-verify-localisation-and-checkpoints.md) [R1-S4b](R1-S4b-intent-classes-and-sizing.md) [R1-S10a](R1-S10a-keep-and-protect.md); **U** [U3b](U3b-glossary-check.md) [U4g](U4g-gerber-viewer.md) [U4m](U4m-import-export-and-outputs.md) [U4n](U4n-plugins-console-and-remote.md) |
| 9 | 6 | **A** [A6b](A6b-simulation-for-agents.md) [A6c](A6c-read-back-the-fab-package-and-more-pictures.md) [A6d](A6d-datasheet-pages.md) [A9a](A9a-review-with-evidence-and-a-rubric.md); **R1** [R1-S3c](R1-S3c-local-check.md) [R1-X1](R1-X1-legalisation-experiments.md) |
| 10 | 3 | **A** [A9b](A9b-intent-verbs.md) [A9d](A9d-families-for-the-rest-of-the-product.md); **R1** [R1-S5a](R1-S5a-plane-map-and-pad-to-plane.md) |
| 11 | 6 | **R1** [R1-S5b](R1-S5b-power-and-decoupling.md) [R1-S9a](R1-S9a-direction-and-geometry.md) [R1-S10b](R1-S10b-local-repair.md) [R1-S10c](R1-S10c-failure-diagnostics.md) [R1-S6a](R1-S6a-global-grid.md) [R1-S7c](R1-S7c-bga-escape.md) |
| 12 | 4 | **R1** [R1-S9b](R1-S9b-margin-and-manufacturing.md) [R1-S11a](R1-S11a-agent-contract.md) [R1-S6b](R1-S6b-pathfinder.md) [R1-S7a](R1-S7a-corridor-and-fast-emit.md) |
| 13 | 4 | **R1** [R1-S11b](R1-S11b-app-panel.md) [R1-S6c](R1-S6c-placement-advice.md) [R1-S7b](R1-S7b-ripup-and-wiring.md) [R1-S8a](R1-S8a-coupled-pairs.md) |
| 14 | 2 | **R1** [R1-S8b](R1-S8b-length-closure.md) [R1-S11c](R1-S11c-guides-and-advice-ui.md) |

**In the release: 165 packages. After it: 10** ([R1-S6a](R1-S6a-global-grid.md) [R1-S6b](R1-S6b-pathfinder.md) [R1-S6c](R1-S6c-placement-advice.md) [R1-S7a](R1-S7a-corridor-and-fast-emit.md) [R1-S7b](R1-S7b-ripup-and-wiring.md) [R1-S7c](R1-S7c-bga-escape.md) [R1-S8a](R1-S8a-coupled-pairs.md) [R1-S8b](R1-S8b-length-closure.md) [R1-S11c](R1-S11c-guides-and-advice-ui.md) [W5D](W5D-pop-out-editor-window.md)).

**Longest chain inside the release** (13 packages; it sets the earliest possible end): [T1a](T1a-tool-lifecycle.md) → [R0a](R0a-router-inputs-and-silent-failures.md) → [R0b](R0b-router-result-progress-cancel.md) → [R1-S1a](R1-S1a-determinism-and-pair-soundness.md) → [R1-S1b](R1-S1b-field-probe-and-same-net.md) → [R1-S1c](R1-S1c-sizes-by-area.md) → [R1-S3a](R1-S3a-tile-cache.md) → [R1-S3b](R1-S3b-verify-localisation-and-checkpoints.md) → [R1-S3c](R1-S3c-local-check.md) → [R1-S5a](R1-S5a-plane-map-and-pad-to-plane.md) → [R1-S10b](R1-S10b-local-repair.md) → [R1-S11a](R1-S11a-agent-contract.md) → [R1-S11b](R1-S11b-app-panel.md)

**Longest chain of the whole plan** (14 packages): [T1a](T1a-tool-lifecycle.md) → [R0a](R0a-router-inputs-and-silent-failures.md) → [R0b](R0b-router-result-progress-cancel.md) → [R1-S1a](R1-S1a-determinism-and-pair-soundness.md) → [R1-S1b](R1-S1b-field-probe-and-same-net.md) → [R1-S1c](R1-S1c-sizes-by-area.md) → [R1-S3a](R1-S3a-tile-cache.md) → [R1-S3b](R1-S3b-verify-localisation-and-checkpoints.md) → [R1-S3c](R1-S3c-local-check.md) → [R1-S5a](R1-S5a-plane-map-and-pad-to-plane.md) → [R1-S6a](R1-S6a-global-grid.md) → [R1-S7a](R1-S7a-corridor-and-fast-emit.md) → [R1-S8a](R1-S8a-coupled-pairs.md) → [R1-S8b](R1-S8b-length-closure.md)

**Start these first**, because the most packages wait on them (the number of direct dependents in brackets): [U0f](U0f-design-bar-measured.md) (41), [U1a](U1a-dialog-shell.md) (22), [R0b](R0b-router-result-progress-cancel.md) (17), [A2a](A2a-do-session-save-and-hints.md) (11), [R0a](R0a-router-inputs-and-silent-failures.md) (11), [R1-S2a](R1-S2a-whole-board-harness.md) (11), [W3A](W3A-docked-panels.md) (10), [R1-S4a](R1-S4a-intent-core.md) (10), [A1a](A1a-honest-benchmark.md) (9), [U2b](U2b-state-ladder.md) (9), [W1A](W1A-title-bar-and-frame.md) (8), [R1-S3b](R1-S3b-verify-localisation-and-checkpoints.md) (8)

**What can ship without what.** The release needs tracks S, W, T, U, O, C, A, R0, the [A] and [B] packages of R1, and L. The [C-later] packages of R1 (the global router, pairs and length, BGA escape, the blind human gate) are after the release. Inside track A, `AG0-agent-coverage.md` section 8 marks what is deferred (AG-21 to AG-23) and A9b is built only if the traces of A1a show the chain it serves.

## Files many packages touch

| File | Packages | Which, in order of level |
| --- | --- | --- |
| `crates/engine/src/core/pcb_route_auto.rs` | 25 | L1 R0a R1-S1d A3f R0b R1-S1a A4a R1-S3a R1-S4a R1-S10a R1-S3b R1-S5a R1-S10b R1-S5b R1-S6a R1-S7c R1-S9a R1-S11a R1-S6b R1-S7a R1-S6c R1-S7b R1-S8a R1-S11c R1-S8b |
| `crates/app/src/shell/mod.rs` | 24 | O1 S5b T1a T3a W1A W3C T2c W1B W1D W3A O2a S1c S2a W3D W5A O2b R0e S1e W4A W5B R0c W5C U1d T4a |
| `crates/engine/src/core/pcb_route_field.rs` | 18 | R0a R0b R1-S1b R1-S1c R1-S3a R1-X1 R1-S5a R1-S6a R1-S7c R1-S9a R1-S6b R1-S7a R1-S9b R1-S6c R1-S7b R1-S8a R1-S11c R1-S8b |
| `crates/app/src/shell/keymap.rs` | 18 | O1 T3a T2a W1B T3c W5A A7d O3a R0c U2h W5C C4 O3c O3d T2b T4a U3d R1-S11b |
| `crates/ax/src/do_tool.rs` | 15 | A1a A2b W3C A2a A3f A8a A6a A7b A8b R0e A7d A4b A5 A8c R1-S11a |
| `crates/app/src/shell/scene_table.rs` | 12 | U0a O2a T4b U0b U0c U0d U0e W3B U2b R0c W4B R1-S11b |
| `crates/cli/src/surface.rs` | 11 | A1a S1a A2a A7c A3a A3c A6a A7a A4a A4b A5 |
| `crates/cli/src/session.rs` | 9 | S1a S3f A2a A7c A7a A4a A4b A5 R1-S11a |
| `xtask/src/theme_scan.rs` | 8 | U1a U1b U2a U2b U1c U2d U2i U2j |
| `xtask/src/main.rs` | 8 | A1a R1-S2a R1-S2c U0a A9c R1-S2d L3 U3b |
| `crates/plugins/src/host.rs` | 8 | S3a S3d A3f A8a A6a R0e A6b A6d |
| `crates/engine/src/core/mod.rs` | 8 | S1a T1c R1-S2b S2a A6e A7b C2 C5 |
| `crates/app/src/shell/workspace/mod.rs` | 8 | S3b S3e S1c W5A S1e S2b W5C W5D |
| `crates/app/src/shell/hud.rs` | 8 | W1A W3A W3D W5A W5B U2f U4l U3d |
| `crates/cli/src/mcp.rs` | 6 | S3f A2a A8a S2b A4a A4b |
| `crates/ax/src/ax/surface.rs` | 6 | A3d A3c A5 A8c A6c A9a |
| `crates/app/src/tools/route/autoroute.rs` | 6 | T1a R0a R0b R0e R0c R1-S11b |
| `crates/app/src/shell/palette/form.rs` | 6 | S5a S5b U1a U2c U2f U3c |
| `crates/app/src/shell/palette/enable.rs` | 6 | T3a W3C R0a T3b T3c R0c |
| `crates/app/src/shell/frame.rs` | 6 | W1A W1D W3A W5A W5B U2j |
| `crates/app/src/main.rs` | 6 | W1A W1B W1D W1C S1e L3 |

## The packages

### S: Safety of the user's work

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [S1a](S1a-disk-stamps-and-project-lock.md) | Disk stamps and the project lock | Sonnet | S-1 | L | nothing | 1 |
| [S1b](S1b-open-and-recovery.md) | Open and recovery | Ember | S-1 | L | S1a | 2 |
| [S1c](S1c-app-save-paths.md) | App save paths | Ember | S-1 | M | S1a, S1b | 3 |
| [S1d](S1d-overwriting-renames-and-partial-files.md) | Overwriting renames and partial files | Ember | S-1 | M | nothing | 1 |
| [S1e](S1e-leaving-cancel-open-and-settings-writes.md) | Leaving a project, cancelling an open, and settings writes | Ember | S-1 | L | S1a, S1c | 4 |
| [S2a](S2a-panic-containment-on-the-worker.md) | Panic containment on the worker | Ember | S-1 | M | S1a, S1b | 3 |
| [S2b](S2b-other-crash-sites.md) | Other crash sites | Ember | S-1 | M | S1e | 5 |
| [S3a](S3a-plugin-trust-and-sandbox.md) | Plugin consent, trust and sandbox edges | Sonnet | S-2 | L | nothing | 1 |
| [S3b](S3b-api-server-robustness.md) | IPC API server: connections, tabs, size, timeouts and panics | Ember | S-2 | L | nothing | 1 |
| [S3c](S3c-api-correctness.md) | IPC API: ranges, text attributes and ids | Ember | S-2 | M | S3b | 2 |
| [S3d](S3d-plugin-run-lifecycle.md) | Plugin runs: stop on time, stop on Cancel, no half-written exports | Ember | S-2 | L | S3a | 2 |
| [S3e](S3e-api-plugin-processes.md) | API and SWIG plugin processes: drain, stop, never wedge the gate | Ember | S-2 | M | nothing | 1 |
| [S3f](S3f-mcp-attached-calls.md) | Attached MCP calls: cancel, ping, one reconnect | Ember | S-2 | M | nothing | 1 |
| [S4a](S4a-argument-layer-and-coordinate-range.md) | Argument layer and coordinate range | Ember | S-2 | L | nothing | 1 |
| [S4b](S4b-argument-validation-sweep.md) | Argument validation sweep | Ember | S-2 | L | S4a, S4c | 2 |
| [S4c](S4c-rules-from-the-open-design.md) | Design rules from the open design, and near placement | Ember | S-2 | M | nothing | 1 |
| [S4d](S4d-stale-and-wrong-results.md) | Stale and false results: autoplace, net classes, fab preflight | Ember | S-2 | M | S4c | 2 |
| [S5a](S5a-dialog-input-validation.md) | Dialog input validation | Ember | S-2 | L | nothing | 1 |
| [S5b](S5b-dialog-lifecycle.md) | Dialog lifecycle | Ember | S-2 | L | nothing | 1 |

### W: Window and shell

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [W1A](W1A-title-bar-and-frame.md) | Title bar and the frame function of the approved window | Sonnet | W | L | nothing | 1 |
| [W1B](W1B-native-menu-bar.md) | Native macOS menu bar | Ember | W | L | W1A | 2 |
| [W1C](W1C-open-files-drop-and-quit.md) | Open files from Finder, drop, and quit that always works | Ember | W | M | W1A, W1B | 3 |
| [W1D](W1D-window-frame-memory-and-title.md) | Window frame memory, window title and the edited dot | Ember | W | M | W1A | 2 |
| [W3A](W3A-docked-panels.md) | Docks: sidebar, inspector, bottom dock, free rectangle, refit | Ember | W | L | W1A | 2 |
| [W3B](W3B-checks-panel.md) | The Checks tab in the bottom dock | Ember | W | L | W3A, W3C, W1A | 3 |
| [W3C](W3C-checks-tell-the-truth.md) | Checks tell the truth | Ember | W | M | nothing | 1 |
| [W3D](W3D-readout-rail.md) | The readout rail | Ember | W | M | W3A | 3 |
| [W4A](W4A-one-feedback-system.md) | One feedback system | Ember | W | L | W3A, W3B, W3D | 4 |
| [W4B](W4B-migrate-feedback-call-sites.md) | Migrate toast call sites to the table | Ember | W | L | W4A | 5 |
| [W5A](W5A-split-view-model.md) | Split view model: any two of Board, Schematic and 3D | Sonnet | W | L | W1A, W3A | 3 |
| [W5B](W5B-split-view-in-the-frame.md) | Split view in the approved frame | Ember | W | M | W5A, W1A, W3A, W3B, W3D | 4 |
| [W5C](W5C-split-view-keys-memory-and-probing.md) | Split view: keys between halves, memory per project, probing | Ember | W | M | W5A, W5B, W1D, W3A | 5 |
| [W5D](W5D-pop-out-editor-window.md) | Pop an editor out into its own window (optional, not in the first release) | Sonnet | after the release | XL | W5C | 6 |

### T: Tools, keys and commands

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [T1a](T1a-tool-lifecycle.md) | One tool lifecycle: Esc, tool switch and view switch end the running tool | Sonnet | T-C | M | nothing | 1 |
| [T1b](T1b-press-hold-and-delete-tool.md) | A held press is still a drag; the Delete tool asks when two items overlap | Ember | T-C | S | nothing | 1 |
| [T1c](T1c-engine-edit-gaps.md) | Move Exactly, arrays, Align and Delete refuse items they should handle | Ember | T-C | S | nothing | 1 |
| [T2a](T2a-kicad-symbol-keys-and-veteran-default.md) | KiCad's shifted-symbol keys work, and a veteran's first launch uses their keys | Ember | T-C | S | O1 | 2 |
| [T2b](T2b-key-differences-and-mac-keys.md) | Keys a KiCad hand knows, no key a MacBook lacks, and the list of what differs | Ember | T-C | M | O3a, T2a, W1B | 6 |
| [T2c](T2c-mouse-trackpad-and-hover.md) | The hand: scroll that zooms, keys on the hovered item, double-click that opens the item | Ember | T-C | M | T1b | 2 |
| [T3a](T3a-common-and-viewer-commands.md) | Command repairs: zoom, 3D viewer, Gerber viewer, table selection, Rescue | Ember | T-C | S | nothing | 1 |
| [T3b](T3b-board-and-footprint-commands.md) | Command repairs: board and footprint editors | Ember | T-C | S | T3a | 2 |
| [T3c](T3c-schematic-symbol-and-project-commands.md) | Command repairs: schematic, symbol editor, plugins, and the unsure rows | Ember | T-C | S | T3b | 3 |
| [T3d](T3d-palette-and-menu-agree.md) | The palette and the menus use one name for one command | Ember | T-C | M | T3a, T3b, T3c, O3a | 6 |
| [T4a](T4a-work-like-kicad.md) | Work like KiCad: keys, scroll and motion as one switch | Ember | T-C | S | O1, O2a, O3a, T2b, T2c | 7 |
| [T4b](T4b-selection-filter-in-the-dock.md) | The Selection Filter lives in the right dock | Ember | T-C | S | W3A | 3 |

### U: Screens

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [U0a](U0a-scene-gate-and-grades.md) | Scene contract, the sweep gate and the grade scale | Ember | U-1 | M | U0f | 2 |
| [U0b](U0b-seeds-git-compare-manager.md) | Seeds: a Git repository, two revisions, recent projects, an autosave file | Ember | U-1 | M | U0a | 3 |
| [U0c](U0c-seeds-simulator-3d-machine.md) | Seeds: a working simulator, the 3D models, the machine | Ember | U-1 | M | U0a | 3 |
| [U0d](U0d-seeds-sheet-symbol-footprint.md) | Seeds: the sheet, symbol, footprint and drawing sheet scenes that stage nothing | Ember | U-1 | L | U0a | 3 |
| [U0e](U0e-seeds-board-gerber-rules-plugins.md) | Seeds: the board, Gerber, rule editor, plugin and dialog scenes that stage nothing, and the zoom of the rest | Ember | U-1 | L | U0a | 3 |
| [U0f](U0f-design-bar-measured.md) | The bar, written down: section 8 of `docs/design-bar.md` | Sonnet | U-1 | S | nothing | 1 |
| [U1a](U1a-dialog-shell.md) | One dialog shell: size, scroll, pinned footer, close, primary that follows validity | Sonnet | U-1 | L | U0a, S5b, U0f | 3 |
| [U1b](U1b-migrate-simple-dialogs.md) | Move the 22 simple hand-built dialogs onto the shell | Ember | U-1 | L | U1a, U0f | 4 |
| [U1c](U1c-migrate-wide-dialogs.md) | Move the 21 table and sidebar dialog frames onto the shell | Ember | U-1 | L | U1a, U1b, U0f | 5 |
| [U1d](U1d-dialog-over-dialog.md) | No dialog opens over a dialog: steps, side panes, popovers and sections | Ember | U-1 | L | U1a, U1b, U1c, U2h, U0f | 6 |
| [U1e](U1e-one-editor-per-object.md) | A properties dialog and the inspector no longer edit the same object at once | Ember | U-1 | M | U1a, W3A, U0f | 4 |
| [U2a](U2a-text-and-paths.md) | Text that is cut and paths that are typed: one `cut` rule and one path field | Ember | U-2 | M | U1a, U0f | 4 |
| [U2i](U2i-truncation-sweep.md) | The sweep: every cut line gets its tooltip | Ember | U-2 | M | U2a, U0f | 5 |
| [U2b](U2b-state-ladder.md) | Control states you can tell apart: selected, hover, disabled, read-only, edited, focus | Ember | U-2 | M | U0a, U1a, U0f | 4 |
| [U2c](U2c-check-radio-switch.md) | One checkbox, one radio, one switch | Ember | U-2 | S | U2b, U0f | 5 |
| [U2d](U2d-scroll-cue.md) | Scroll regions that show there is more | Ember | U-2 | M | U2b, U0f | 5 |
| [U2e](U2e-confirm-family.md) | Confirm dialogs and destructive buttons that cannot be mistaken | Ember | U-2 | M | U1a, U0f | 4 |
| [U2f](U2f-numbers-units-names.md) | Numbers, units and net names that read the same everywhere | Ember | U-2 | M | U2a, U0f | 5 |
| [U2g](U2g-progress-and-modes.md) | Long work shows progress, and active modes are named | Ember | U-2 | M | U2b, U0f | 5 |
| [U2h](U2h-menus-and-toolbars.md) | Menus that open where they should, and toolbars that name their tools | Ember | U-2 | M | U2b, U0f | 5 |
| [U2j](U2j-motion-tokens.md) | Motion: the approved table, as tokens, applied to every part | Ember | U-2 | M | U0f, U2b | 5 |
| [U3a](U3a-copy-table-app.md) | The copy table: every app string the sweep marked, replaced | Ember | U-2 | L | U1a, U1b, U1c, U0f | 6 |
| [U3e](U3e-copy-table-engine-and-ax.md) | The copy table, engine and agent rows | Ember | U-2 | M | U3a, U0f | 7 |
| [U3d](U3d-platform-key-names.md) | Key names by platform: no "Ctrl", "Alt" or "Cmd+" in a string | Ember | U-2 | S | W1B, T2b, U0f | 7 |
| [U3b](U3b-glossary-check.md) | The glossary is a check: `cargo xtask words` | Ember | U-2 | M | U3a, U3d, U0f | 8 |
| [U3c](U3c-display-names-and-errors.md) | Engine words out of the labels, and errors that say what to do | Ember | U-2 | M | W4A, W4B, U3a, U0f | 7 |
| [U4a](U4a-canvas-previews-and-handles.md) | Previews, carried ghosts and point-editor handles you can see | Ember | U-3 | L | U0d, U0e, U0f | 4 |
| [U4b](U4b-canvas-text-and-fit.md) | Text that does not collide, and fit that includes the text | Ember | U-3 | M | U0d, U0e, U0f | 4 |
| [U4c1](U4c1-board-drawing-and-placing.md) | Board: drawing, placing, arrays, zones | Ember | U-3 | L | U1a, U4a, U4b, U0f | 5 |
| [U4c2](U4c2-board-routing-and-tuning.md) | Board: routing, tuning, measuring | Ember | U-3 | M | U1a, U4a, U2g, U0f | 6 |
| [U4c3](U4c3-board-inspector-and-selection.md) | Board: inspector and multi-selection | Ember | U-3 | M | U2f, U2b, U4b, U0f | 6 |
| [U4d](U4d-schematic-screens.md) | Schematic screens | Ember | U-3 | M | U0d, U1a, U4a, U0f | 5 |
| [U4e](U4e-symbol-editor-and-tables.md) | Symbol editor, pin table, fields table | Ember | U-3 | M | U0d, U1a, U2e, U4b, U0f | 5 |
| [U4f](U4f-footprint-editor.md) | Footprint editor, wizard, pad table | Ember | U-3 | M | U0d, U1a, U4b, U0f | 5 |
| [U4g](U4g-gerber-viewer.md) | Gerber viewer | Ember | U-3 | M | U0e, U2c, U2g, U3c, U0f | 8 |
| [U4h](U4h-viewer-3d.md) | 3D viewer and its dialogs | Ember | U-3 | S | U0c, U1a, U2c, U0f | 6 |
| [U4i](U4i-simulator.md) | Simulator, probe, tuner, measurements (and finding ngspice on a Mac) | Ember | U-3 | M | U0c, U1a, U2d, U0f | 6 |
| [U4j](U4j-vcs-and-compare.md) | Version control panel and the symbol and footprint compare | Ember | U-3 | S | U0b, U1a, U0f | 4 |
| [U4k1](U4k1-setup-dialogs.md) | Board Setup and Schematic Setup | Ember | U-3 | L | U1a, U2b, U2d, U2f, U0f | 6 |
| [U4k2](U4k2-rule-editor.md) | Rule editor and custom rules | Ember | U-3 | M | U0e, U1d, U2f, U4k1, U0f | 7 |
| [U4l](U4l-preferences.md) | Preferences pages | Ember | U-3 | L | U0e, U1a, U2b, U2f, U2d, U0f | 6 |
| [U4m](U4m-import-export-and-outputs.md) | Import, export, plot, print, BOM and jobs | Ember | U-3 | M | U0e, U1b, U1c, U2a, U3c, U0f | 8 |
| [U4n](U4n-plugins-console-and-remote.md) | Plugins, console, remote symbols, database library | Ember | U-3 | M | U0e, U1a, U3c, U2g, U0f | 8 |
| [U4o](U4o-project-manager-palette-about.md) | Project manager, welcome, calculators, language | Ember | U-3 | M | U0b, U1a, U2e, U0f | 5 |
| [U5](U5-dark-small-wide.md) | Dark theme, small windows, wide windows | Ember | U-2 | M | U1a, U2b, U2d, U0a, U0f | 6 |

### O: First run

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [O1](O1-find-and-carry-over-kicad.md) | Find and carry over the user's KiCad | Sonnet | O-L | L | nothing | 1 |
| [O2a](O2a-the-first-screen.md) | The first run: three steps in the main window | Ember | O-L | L | O1, W1A, W3A, U0f | 3 |
| [O2b](O2b-the-first-minute.md) | The first minute: the user's board, opened fast, with proof | Ember | O-L | L | O2a | 4 |
| [O3a](O3a-kicad-words-in-the-palette.md) | KiCad's words in the palette, and Coming from KiCad | Ember | O-L | M | O1, O2b | 5 |
| [O3b](O3b-the-agent-moment.md) | The agent moment, and connecting agents outside Kelvin | Ember | O-L | M | O2a, O2b | 5 |
| [O3c](O3c-front-door-and-empty-states.md) | The front door that stays open, and the empty states | Ember | O-L | M | O2a, O2b, O3a | 6 |
| [O3d](O3d-the-ai-switch.md) | The AI switch: Kelvin without any AI | Ember | O-L | M | O2a, O2b, O3b | 6 |

### C: Convenience

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [C1](C1-fab-handoff-files.md) | Fab hand-off: the BOM an assembler can read, the rotations to check, the order sheet | Ember | T-C | M | A3e | 3 |
| [C2](C2-the-board-starts-right.md) | The board starts right: the fab's rules and stackup at creation, and the setup of the last board | Ember | T-C | L | C3, A3e | 5 |
| [C3](C3-checks-before-export.md) | Checks that stay current: a notice when files go out on an unchecked board, and the mask web and drill rows | Ember | T-C | M | C1, W3C, W3B | 4 |
| [C4](C4-schematic-chores.md) | Schematic chores: the power flag on the ERC marker, and the footprint a generic part starts with | Ember | T-C | M | W3C, C2 | 6 |
| [C5](C5-tidy-silkscreen.md) | Tidy silkscreen: move the reference labels that sit on pads, one preview, one undo | Ember | T-C | M | C4, W3C | 7 |
| [C6](C6-advice-rows-nobody-runs.md) | Advice rows that nobody runs: reference text on the silkscreen, vias in pads, copper balance, via aspect ratio | Ember | T-C | M | C3, C1 | 5 |

### A: Agents

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [A1a](A1a-honest-benchmark.md) | An honest agent benchmark: leaks removed, unseen jobs generated, graded by KiCad | Sonnet | A-1 | L | nothing | 1 |
| [A1b](A1b-comparison-arms-and-unattended-runs.md) | Comparison arms, pre-registered rules and an unattended runner | Ember | A-1 | L | A1a | 2 |
| [A2a](A2a-do-session-save-and-hints.md) | The do tool's session, save gate, hints and check numbers | Sonnet | A-2 | M | A1a | 2 |
| [A2b](A2b-small-surface-defects.md) | Small surface defects: handles, find, units, net names, guessed arguments | Ember | A-2 | M | nothing | 1 |
| [A3a](A3a-new-project-and-outline-edits.md) | Start a project from nothing; edit the outline and shapes | Ember | A-2 | M | A2a | 3 |
| [A3b](A3b-netlist-first-build.md) | Netlist first: kelvin.build makes a connected schematic and a first board | Ember | A-2 | L | A3a, A3c, A2a | 5 |
| [A3c](A3c-library-schematic-reads-and-discovery.md) | Library queries, schematic reads, discovery, typed API and input examples | Ember | A-2 | L | A2b, A3a | 4 |
| [A3d](A3d-measure-and-annotated-pictures.md) | Measure things and save annotated pictures | Ember | A-2 | M | A2a | 3 |
| [A3e](A3e-fab-package-and-cli-name.md) | A fab package in one call with a preflight verdict; a CLI that names itself | Ember | A-2 | M | A1a | 2 |
| [A3f](A3f-results-that-say-what-is-left.md) | Results that say what was left undone; next calls in do | Ember | A-2 | M | A2a | 3 |
| [A4a](A4a-mcp-transport-cancel-progress-annotations.md) | A client's cancel reaches the running command; progress; tool annotations | Ember | A-2 | M | R0b, S3f, S2b | 6 |
| [A4b](A4b-long-jobs-and-recovery.md) | Long jobs an agent can see, wait for, stop and resume; recovery of a dead session | Sonnet | A-2 | L | A4a, R0b, S3f, A2a, S1b | 7 |
| [A5](A5-always-on-text.md) | The always-on text: shorter, true, no benchmark in it | Ember | A-2 | M | A1a, A1b, A2a, A3a, A3b, A3c, A3d, A3e, A3f, A4a, A4b | 8 |
| [A6a](A6a-plan-steps-for-files-programs-and-git.md) | Plan steps for files, programs and Git: the 122 operations that a script refuses get a route | Ember | A-3 | L | A2a, A3a, A7c | 4 |
| [A6b](A6b-simulation-for-agents.md) | Simulation for agents: `kelvin.sim.run` returns numbers, can be stopped, and is a job when it is long | Ember | A-3 | M | A3c, A4a, A4b, A6a, A8c | 9 |
| [A6c](A6c-read-back-the-fab-package-and-more-pictures.md) | Read back what was made: the fab package as data and pictures, a 3D view in `render` | Ember | A-3 | M | A3d, A3e, A8c | 9 |
| [A6d](A6d-datasheet-pages.md) | Datasheet pages: `kelvin.datasheet` finds a phrase, lists the headings and reads one page | Ember | A-3 | M | A3c, A8c | 9 |
| [A6e](A6e-rename-a-net-everywhere.md) | Rename a net everywhere: `net.rename` | Ember | A-3 | M | A2b, A3f | 4 |
| [A6f](A6f-read-the-settings-you-can-set.md) | Read the settings you can set: four missing `setup` pages | Ember | A-3 | S | A3c | 5 |
| [A7a](A7a-the-app-agent-on-the-default-surface.md) | The agent that the app starts uses the default surface | Ember | A-3 | M | A1a, A2a, A3a, A7c | 4 |
| [A7b](A7b-runs-changes-checkpoints.md) | A run as a unit: the change list, checkpoints, undo of all, and a record in the project | Sonnet | A-3 | L | A2a, A3d, A3f | 4 |
| [A7c](A7c-permission-levels.md) | Permission levels for agent sessions: read, design, project, all | Sonnet | A-3 | M | S3a, S1a | 2 |
| [A7d](A7d-the-run-in-the-app.md) | The run in the app: what the agent is doing, apply and review at the end, undo the run | Ember | A-3 | L | A7a, A7b, A7c, U1a, W4A | 5 |
| [A8a](A8a-errors-that-teach.md) | Errors that teach: one contract and a sweep of the empty hints | Ember | A-2 | M | A2a | 3 |
| [A8b](A8b-retry-and-repeat-are-safe.md) | A retried call changes nothing: duplicate references, a call key, deterministic ids | Ember | A-2 | M | A2a, A8a | 4 |
| [A8c](A8c-cursors-and-byte-budgets.md) | Cursors and byte budgets: no reply is cut without a way to the rest | Ember | A-2 | M | A3c, A3f, A4b | 8 |
| [A8d](A8d-document-is-optional.md) | The `document` argument stops being a wall: infer it, or list the choices | Ember | A-2 | S | A8a | 4 |
| [A9a](A9a-review-with-evidence-and-a-rubric.md) | A review that shows its evidence and its limits: `kelvin.review()` | Ember | A-1 | M | A1a, A3c, A3d, A8c | 9 |
| [A9b](A9b-intent-verbs.md) | Intent verbs, only where traces show the chain: `decouple` and `place group` | Ember | A-1 | M | A1a, A3d, A3f, A7b, A9a | 10 |
| [A9c](A9c-the-benchmark-as-a-standing-gate.md) | The benchmark as a standing gate: nightly runs, a generated scoreboard, a deny list, a text hash | Ember | A-1 | M | A1a, A1b | 3 |
| [A9d](A9d-families-for-the-rest-of-the-product.md) | Benchmark families for the rest of the product: `setup`, `library`, `sim`, `fabcheck`, `app` | Ember | A-1 | M | A1a, A6b, A6c, A6f, A7a | 10 |

### R0: Autorouter: defects that do not wait

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [R0a](R0a-router-inputs-and-silent-failures.md) | The router sees every layer, pad and zone connection, or says what it skipped | Sonnet | R-1 | M | T1a | 2 |
| [R0b](R0b-router-result-progress-cancel.md) | One result, a phase on screen, a cancel that works | Sonnet | R-1 | L | R0a, T1a | 3 |
| [R0c](R0c-router-panel.md) | The autoroute panel: scope, options, preview, per-net keep | Ember | R-1 | L | R0a, R0b, R0e, T1a, W3A | 5 |
| [R0d](R0d-router-honest-numbers.md) | Honest router numbers: the kept runs and the release notes written from them | Ember | R-1 | S | R1-S2a, R0a, R0b | 4 |
| [R0e](R0e-router-result-reaches-agent-cli-user.md) | What an autoroute left open reaches the agent, the CLI and the user | Ember | R-1 | M | R0b, S3a, S3d, T1a | 4 |

### R1: Autorouter: the new core

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [R1-S2a](R1-S2a-whole-board-harness.md) | The router benchmark: whole board, partial sets, synthetic boards, and the ledger of targets | Sonnet | R-2 | L | nothing | 1 |
| [R1-S2b](R1-S2b-quality-scorer.md) | The quality scorer: what a designer would see, counted | Sonnet | R-2 | M | R1-S2a | 2 |
| [R1-S2c](R1-S2c-synthetic-fixtures.md) | Six small boards that each prove one requirement | Ember | R-2 | M | R1-S2a | 2 |
| [R1-S1d](R1-S1d-keep-the-world-on-rule-boards.md) | A board with a .kicad_dru rule no longer rebuilds the world after every connection | Ember | R-2 | S | R1-S2a | 2 |
| [R1-S1a](R1-S1a-determinism-and-pair-soundness.md) | Same input gives the same file; a pair breach cannot loop; tuned copper is verified | Sonnet | R-2 | M | R0a, R0b | 4 |
| [R1-S1b](R1-S1b-field-probe-and-same-net.md) | The field probe measures the real item; a net does not cross itself | Sonnet | R-2 | M | R0a, R0b, R1-S1a | 5 |
| [R1-S1c](R1-S1c-sizes-by-area.md) | Track width and via size follow the rule area, in the search | Sonnet | R-2 | L | R0a, R0b, R1-S1b, R1-S1d | 6 |
| [R1-S3a](R1-S3a-tile-cache.md) | The tile cache survives a committed net | Sonnet | R-2 | M | R1-S1b, R1-S1c, R1-S1d, R0a, R0b | 7 |
| [R1-S3b](R1-S3b-verify-localisation-and-checkpoints.md) | The gate is cheap to repeat, and a stopped run keeps its last clean copper | Sonnet | R-2 | M | R0b, R1-S1a, R1-S3a | 8 |
| [R1-S3c](R1-S3c-local-check.md) | A check of one window of the board, fast and equal to the full check inside that window | Sonnet | R-2 | M | R1-S3b, R1-S2a | 9 |
| [R1-X1](R1-X1-legalisation-experiments.md) | Three experiments before the corridor router is built | Sonnet | R-2 | S | R1-S1b, R1-S1c, R1-S1d, R1-S3a, R1-S3b, R1-S2a | 9 |
| [R1-S2d](R1-S2d-head-to-head-and-review-pack.md) | Head to head with Freerouting, and a blind pack for a human to judge | Ember | R-2 | M | R1-S2a, R1-S2b | 3 |
| [R1-gate](R1-gate.md) | Who runs the router suite, on which machine, how long it takes, and what blocks a merge | Ember | R-2 | S | R1-S2a, R1-S2b, R1-S2c, R1-S2d | 4 |
| [R1-S4a](R1-S4a-intent-core.md) | The router knows what each net is for: power, ground, pairs, clocks, buses, decoupling | Sonnet | R-2 | L | R0a, R0b, R1-S2a, R1-S1c | 7 |
| [R1-S4b](R1-S4b-intent-classes-and-sizing.md) | Analog, switch node, high voltage and RF nets are named, and the intent sets widths and spacing | Ember | R-2 | M | R1-S4a, R1-S1c, R1-S2c | 8 |
| [R1-S5a](R1-S5a-plane-map-and-pad-to-plane.md) | Pours stay filled and the router drops pads into them | Sonnet | R-2 | L | R0a, R0b, R1-S3c, R1-S4a, R1-X1 | 10 |
| [R1-S5b](R1-S5b-power-and-decoupling.md) | Power is routed as power: decoupling first, wide where it can be, several vias where it must carry current | Ember | R-2 | M | R1-S4a, R1-S4b, R1-S5a, R0a, R1-S3c | 11 |
| [R1-S9a](R1-S9a-direction-and-geometry.md) | Tracks run straight where they can: layer direction, no diagonal slashes, no acid traps, no redundant vias | Sonnet | R-2 | L | R1-S2b, R1-S3c, R1-S5a, R1-S1a, R0b | 11 |
| [R1-S9b](R1-S9b-margin-and-manufacturing.md) | Tracks stop hugging the fab minimum, vias stay off silkscreen and holes, small parts get even entries | Ember | R-2 | M | R1-S9a, R1-S5b, R1-S3c, R1-S2b | 12 |
| [R1-S10a](R1-S10a-keep-and-protect.md) | Existing copper stays, a good result can be kept by net or by region, and the rest run again | Sonnet | R-1 | M | R0b, R0c, R0e, R1-S1a, R1-S4a, R1-S2a | 8 |
| [R1-S10b](R1-S10b-local-repair.md) | Move a part, repair around it: only the copper near it is touched, in seconds | Sonnet | R-1 | M | R1-S10a, R1-S3c, R1-S3b, R1-S5a, R1-X1, R0b | 11 |
| [R1-S10c](R1-S10c-failure-diagnostics.md) | Every connection that stays open says what blocks it, by how much, and what to do | Ember | R-1 | M | R0a, R0b, R1-S5a, R1-S3b | 11 |
| [R1-S11a](R1-S11a-agent-contract.md) | The agent's contract for a whole-board autoroute: intent as data, a job it can poll and stop, a result it can page | Ember | R-1 | M | A4b, R0b, R0e, R1-S3b, R1-S4a, R1-S10a, R1-S10b, R1-S10c, A5 | 12 |
| [R1-S11b](R1-S11b-app-panel.md) | The app shows what the router understood, draws the clean part while it runs, and lets the user fix and keep | Ember | R-1 | L | R0c, R1-S11a, R1-S4a, R1-S4b, R1-S10a, R1-S10b, R1-S10c, R1-S3b, T1a | 13 |
| [R1-S6a](R1-S6a-global-grid.md) | The global grid: capacity of every cell of the board, layer by layer | Sonnet | after the release | M | R1-S5a, R1-S4a, R1-S1c, R1-X1 | 11 |
| [R1-S6b](R1-S6b-pathfinder.md) | Global routing by negotiated congestion: trees per net, layer assignment, no overflow | Sonnet | after the release | M | R1-S6a, R1-S4a, R1-S5a, R1-S2a | 12 |
| [R1-S6c](R1-S6c-placement-advice.md) | Placement advice: which part to rotate or shift so the board routes | Sonnet | after the release | S | R1-S6b, R1-S10c | 13 |
| [R1-S7a](R1-S7a-corridor-and-fast-emit.md) | Detailed routing inside a corridor, and direct emission of the clean paths | Sonnet | after the release | M | R1-S6a, R1-S1d, R1-S3a, R1-S3c, R1-S10a, R1-X1 | 12 |
| [R1-S7b](R1-S7b-ripup-and-wiring.md) | Bounded rip-up, and the whole pipeline wired: global, escape, detailed, verify | Sonnet | after the release | M | R1-S6b, R1-S7a, R1-S7c, R1-S10a, R1-S3b | 13 |
| [R1-S7c](R1-S7c-bga-escape.md) | BGA and fine-pitch escape: dogbones, outer rings, inner balls by flow | Sonnet | after the release | M | R1-S1c, R1-S4a, R1-S5a | 11 |
| [R1-S8a](R1-S8a-coupled-pairs.md) | Differential pairs routed as one object, with symmetric via pairs | Sonnet | after the release | M | R1-S4a, R1-S5a, R1-S7a, R1-S1a | 13 |
| [R1-S8b](R1-S8b-length-closure.md) | Length and skew closure in a local copy of the node, inside the verify loop | Sonnet | after the release | M | R1-S8a, R1-S3b, R1-S3c, R1-S1a | 14 |
| [R1-S11c](R1-S11c-guides-and-advice-ui.md) | Steering guides, layer bias, advice in the panel, and the stage C blind gate | Sonnet | after the release | S | R1-S11b, R1-S6b, R1-S6c, R1-S2d, R1-S7b | 14 |

### L: Launch ledger

| Package | What it delivers | Built by | Group | Size | After | Level |
| --- | --- | --- | --- | --- | --- | --- |
| [L1](L1-release-hygiene.md) | Release hygiene: small fixes and document corrections from the known-open ledger | Ember | O-L | M | nothing | 1 |
| [L2](L2-human-and-real-machine-checks.md) | Checks that need a person, a screen or an account: the owner's checklist | owner | O-L | S | O1, O2a, O2b, O3a, O3b, O3c, L1 | 7 |
| [L3](L3-release-gate.md) | The release gate, and the limits the notes must state | Ember | O-L | L | L1, O2a, O2b | 5 |


## Where the evidence is

- The audit reports: `docs/audit/2026-12-09/` (code findings by area, the KiCad veteran's review, the command inventory, the copy sweep, the known-open ledger, research on agents, onboarding and repeated chores, the autorouter state, Neon's router specification and evidence, the screen findings by batch in `ui-findings/`, and the screen themes).
- The screen map: `U-screens-map.tsv` (one line per theme and screen finding, with the package that owns it). The agent coverage matrix: `AG0-agent-coverage.md`. What was cut from the convenience list and why: `C0-convenience-cut.md`.
- The mockups: `mockups/` (pictures, and `build.py` with `main.tpl.html` and `data.json`, which write the live HTML mockups from the app's own fonts, tokens and icon paths).
- Not in the repository, on the owner's MacBook under `~/kelvin-build/audit/`: the 1,182 headless screen snapshots (`ui/snaps/light/`), the 163 benchmark transcripts of 2026-12-08 (`bench-runs/`), the three real agent jobs (`ax-runs/`), the scene wrapper `kapp` and `ui/snap-scene.sh`.
