# Owner decisions in the release plan, with the default of each

Each package states the decisions that belong to the owner and what happens without an answer. Execution does not wait for any of them: the stated default applies. This file is generated from the packages (`## Owner decisions` of each); edit the package, not this file.

Packages with decisions: 101. Decisions: about 137.

## A1a An honest agent benchmark: leaks removed, unseen jobs generated, graded by KiCad

Package: [A1a-honest-benchmark.md](A1a-honest-benchmark.md)

1. Who writes and holds the first sealed pool. Recommendation: someone who does not edit Kelvin writes 6 jobs per family from boards they own and keeps them outside the repository; the orchestrator never reads them. Default if no answer: the executor ships the loader only, and the report says "no sealed pool".
2. Whether the published 0.42x figure is withdrawn from the site and launch posts. Recommendation: replace it with the result of this suite (unseen jobs only) when it exists; until then say "tuned on 12 tasks". I did not check where the figure appears (`site/src/content/every.json` has a `kelvin: 0.428` value that may be another measure; I did not read it). Default: the executor lists every place with `rg '0\.42' README.md site docs` in the PR text and changes none.

## A1b Comparison arms, pre-registered rules and an unattended runner

Package: [A1b-comparison-arms-and-unattended-runs.md](A1b-comparison-arms-and-unattended-runs.md)

1. Release-comparison budget: about 400 USD per full comparison. Recommendation: approve one comparison before the launch and the `smoke` plan daily (about 5 USD). Default: the executor delivers the runner and runs only `smoke` and one `kicad-skill` against `kelvin` pair on `route` (about 15 USD) to prove it works.
2. Who reviews the KiCad skill for fairness. Recommendation: the person who wrote `kicad-veteran.md`. Default: the orchestrator.

## A2b Small surface defects: handles, find, units, net names, guessed arguments

Package: [A2b-small-surface-defects.md](A2b-small-surface-defects.md)

1. One unit at the whole agent surface (bare numbers are millimetres in `kelvin.apply`, nanometres only as `"250000nm"`). Recommendation: do it, as its own release step with a migration of the plugin scaffolds, `kelvin.d.ts`, the instruction text and the benchmark prompts, because it removes a whole class of errors for good. Default if no answer: step 10 only (the guard); the instruction text keeps "write mm(1.27)".

## A3b Netlist first: kelvin.build makes a connected schematic and a first board

Package: [A3b-netlist-first-build.md](A3b-netlist-first-build.md)

1. Where the verb lives: JavaScript composition (this plan) or a Rust engine command `design.build` (callable from `do {plan}`, the CLI and the app). Recommendation: JavaScript now, because it uses only tested public calls and ships in days; promote to a Rust command only if the A1a `design` family shows the JavaScript limits (5 s of script time per call chain) binding. Default: JavaScript.

## A3e A fab package in one call with a preflight verdict; a CLI that names itself

Package: [A3e-fab-package-and-cli-name.md](A3e-fab-package-and-cli-name.md)

1. The usage text prints `kelvin` instead of `kicad-cli`: a deviation entry under rule 37. Recommendation: accept (the cost of the exact port is an agent that hands the user's fab job to another program, as j1 did). Default if no answer: the executor makes steps 1 to 3 and 4's help list, and leaves `PROGRAM_NAME` as it is, writing the finding under `## For the orchestrator` in its progress file.

## A4a A client's cancel reaches the running command; progress; tool annotations

Package: [A4a-mcp-transport-cancel-progress-annotations.md](A4a-mcp-transport-cancel-progress-annotations.md)

1. A `read` tool: `read {code}`, the same sandbox as `do`, unable to change the design, annotated read-only, so a client can approve it once. Cost: one more tool (about 250 bytes in `tools/list`) and a clause in the instructions. Benefit: fewer permission prompts for reads, if a client uses `readOnlyHint`; I did not verify that Claude Code, Codex or Cursor do (the benchmark runs with `bypassPermissions`, which hides the prompt cost). Recommendation: no, until a client is shown to use the hint. Without an answer: no.

## A4b Long jobs an agent can see, wait for, stop and resume; recovery of a dead session

Package: [A4b-long-jobs-and-recovery.md](A4b-long-jobs-and-recovery.md)

1. Default `wait`: 45 s. A call that takes longer returns a job. Shorter means more polling turns (each turn costs the agent tokens); longer risks a client timeout (not verified for any client). Recommendation 45; the `limit` default is 120 s, the sandbox's own. Without an answer: 45 and 120.
2. Step 6 (recovery for MCP sessions) is about a third of the package and touches the app's autosave. Recommendation: do it in this release because an agent session killed with unsaved work is the worst outcome of a long run; if the date is tight, ship steps 1 to 5 and 7 first.

## A5 The always-on text: shorter, true, no benchmark in it

Package: [A5-always-on-text.md](A5-always-on-text.md)

1. If arm (c) (no instructions at all, descriptions only) matches arm (b), should the instructions go to a one-line pointer? Recommendation: decide from the measured table; if equal on pass rate and cost, ship the shorter text (a five-line instructions block) and keep the verbs in the `do` description. Without an answer: ship (b) as written.
2. The `FILES` and `LONG RUNS` blocks name verbs that only exist after A3e and A4b. If either package is cut from the release, delete its block here before shipping: the text must never name a verb that does not exist (the test of step 5 enforces it for `kelvin.*` names, not for `do` arguments: add `wait limit job stop accept create` to its list).

## A7b A run as a unit: the change list, checkpoints, undo of all, and a record in the project

Package: [A7b-runs-changes-checkpoints.md](A7b-runs-changes-checkpoints.md)

D2 (no scratch Git branch; default none). The local-history title is mine; the owner can change the wording.

## A7c Permission levels for agent sessions: read, design, project, all

Package: [A7c-permission-levels.md](A7c-permission-levels.md)

D1: the default level for an unattended session. Recommended and default: `project`. D3: no merge of an agent's file edits with a person's (default: none). Both are recorded in `AG0-agent-coverage.md` section 6.

## A7d The run in the app: what the agent is doing, apply and review at the end, undo the run

Package: [A7d-the-run-in-the-app.md](A7d-the-run-in-the-app.md)

The default mode. Recommended and default: `Review each change`, because it is what the app does now; a person who runs long jobs picks the other. The owner may prefer the new mode as the default for new projects; that changes what a first-time user sees and is a taste call.

## A8b A retried call changes nothing: duplicate references, a call key, deterministic ids

Package: [A8b-retry-and-repeat-are-safe.md](A8b-retry-and-repeat-are-safe.md)

D8: deterministic ids opt-in only (default). If the orchestrator refuses the entry in `docs/deviations.md`, step 3 is dropped and AG-15 stays as written, S3.

## A9a A review that shows its evidence and its limits: `kelvin.review()`

Package: [A9a-review-with-evidence-and-a-rubric.md](A9a-review-with-evidence-and-a-rubric.md)

The not-covered list is a public statement of what Kelvin does not review; the owner reads it before it ships.

## A9c The benchmark as a standing gate: nightly runs, a generated scoreboard, a deny list, a text hash

Package: [A9c-the-benchmark-as-a-standing-gate.md](A9c-the-benchmark-as-a-standing-gate.md)

The nightly's dollar budget. Recommended default: 20 USD per night, one arm. The owner can set 0 (the command exists and is run by hand).

## C1 Fab hand-off: the BOM an assembler can read, the rotations to check, the order sheet

Package: [C1-fab-handoff-files.md](C1-fab-handoff-files.md)

1. PCBWay columns (step 5): recommendation, read the page and adopt it. Default if the page cannot be read: leave KiCad's columns and add the `Columns` Info row.

## C2 The board starts right: the fab's rules and stackup at creation, and the setup of the last board

Package: [C2-the-board-starts-right.md](C2-the-board-starts-right.md)

1. Does KiCad 10 keep an unknown root key (`kelvin`) when it saves a `.kicad_pro`? Kelvin keeps it. If KiCad drops it, the choice is lost after a save in KiCad and the form falls back to JLCPCB; nothing breaks. Recommendation: ship; the owner opens one project in KiCad 10 once and looks. Default: ship.
2. Which house is the first-run default? Recommendation: JLCPCB 2 layer (the report: the most common). Default: that.

## C3 Checks that stay current: a notice when files go out on an unchecked board, and the mask web and drill rows

Package: [C3-checks-before-export.md](C3-checks-before-export.md)

1. Tick "Check zone fills before plotting" by default in the Plot, Gerber and Drill dialogs of the app? KiCad leaves it unticked; a stale zone is the most expensive mistake in the report's sources (the forum story: hours cutting tracks with a scalpel; OSH Park does not refill uploaded boards). Recommendation: tick it, with a `docs/deviations.md` entry, because plotting unfilled copper loses the user's work; the orchestrator rules on new deviations (rule 37 of `docs/briefs/lanes.md`). Default if no answer: leave unticked, ship the notice only.

## C5 Tidy silkscreen: move the reference labels that sit on pads, one preview, one undo

Package: [C5-tidy-silkscreen.md](C5-tidy-silkscreen.md)

1. The 0.15 mm floor for every house (the only figure read is JLCPCB's). Recommendation: keep it as a floor under the project's own `silk_clearance`. Default: that.

## O1 Find and carry over the user's KiCad

Package: [O1-find-and-carry-over-kicad.md](O1-find-and-carry-over-kicad.md)

1. May the app copy `user.hotkeys` although KiCad's own migration skips it? Recommendation: yes, one entry in `docs/deviations.md`. Default if no answer: the orchestrator rules under rule 37; the executor builds it behind the ruling and the rest of the package does not wait.
2. Should anyone who brings over KiCad settings start on KiCad's keymap? Recommendation: yes. The first minute must not cost a veteran their hands (Scarr et al., CHI 2011, item 49 of `onboarding-research.md`). The user can turn it off on the first screen. Default: yes.

## O2a The first run: three steps in the main window

Package: [O2a-the-first-screen.md](O2a-the-first-screen.md)

3. **Is "Use AI agents" selected when step 2 opens?** As written: yes, because the product is built around agents, the cards name each agent, **Show files** shows each file, nothing is written before Open, and every entry can be removed later. The alternative is that neither card is selected and Open waits for an answer; it costs every user one more click and protects a user who presses Open without reading. Without an answer: as written.

1. Does Esc on this screen mean "Start fresh"? Recommendation: yes, because the old cancel did the same (KiCad's wizard contract) and the palette undoes it. Default: yes.
2. Should the intro film still play at the very first launch? Decided in O2b.

## O2b The first minute: the user's board, opened fast, with proof

Package: [O2b-the-first-minute.md](O2b-the-first-minute.md)

1. Keep the intro film at the first launch? Recommendation: yes, once, skippable, never in the way. It is the owner's asset and section 7 of the design bar names it. Default: kept as in step 7.
2. Ship two small demo boards? Recommendation: yes. Default: yes, unless a licence forbids it, in which case the executor stops and reports.
3. The in-app claim against KiCad on the user's own file (the race with `kicad-cli`): not for the first release. It needs the owner to change `AGENTS.md` ("the only runtime contact with KiCad is `kicad-cli` inside `xtask`") and the project rule that no scene reaches the network or another program. Default: not built.

## O3b The agent moment, and connecting agents outside Kelvin

Package: [O3b-the-agent-moment.md](O3b-the-agent-moment.md)

1. May the first agent offer appear as a toast after the first board? Recommendation: yes, once, because the owner's bar is a product that explains itself without a tour. Default: yes.

## L2 Checks that need a person, a screen or an account: the owner's checklist

Package: [L2-human-and-real-machine-checks.md](L2-human-and-real-machine-checks.md)

1. Row 18: remove the Windows withhold of Codex if its sandbox holds? Recommendation: only on a pass of both fence tests and row 18's Agent Bar run. Default: stays withheld.
2. Row 20: ship unsigned with a line in the notes? Recommendation: yes for the first public release, with the SmartScreen steps in the README install section. Default: yes.
3. Row 20: keep the self-extracting `.exe` and `.tar.xz`? Recommendation: yes for the first release; an installer is a later package. Default: yes.
4. Row 27: close the hardware rows as `unverified:` and list them as limits. Default: yes.

## L3 The release gate, and the limits the notes must state

Package: [L3-release-gate.md](L3-release-gate.md)

1. The F! rows (KNOWN-21, 22, 131, 132, 133 and 40): do they block the release? Recommendation: KNOWN-21 and 132 (a user edit or a rule change passing an agent's save unchecked) block, because they can write an unchecked board; 40 and 133 get a line in the notes and a default off for network reach of `library.items` if that is a one-line change. Default if no answer: all six are stated in the notes and do not block.
2. G10's cost (about $4.50 per run, owner's agent logins): run once per release candidate. Default: yes.
3. Whether scene hashes may be compared across machines (font and GPU differences): recommendation: no, the check compares scenes within one run on one machine. Default: no.

## O3d The AI switch: Kelvin without any AI

Package: [O3d-the-ai-switch.md](O3d-the-ai-switch.md)

1. **What a user who upgrades from 0.1 gets.** As written: AI stays on, because they had the bar and nothing asked them. Without an answer: as written.

## R0a The router sees every layer, pad and zone connection, or says what it skipped

Package: [R0a-router-inputs-and-silent-failures.md](R0a-router-inputs-and-silent-failures.md)

1. **May the router narrow a track below its net class width at a pad?** Recommendation: yes, to at most half of the class width and never below the board minimum, always listed in `narrowed`, shown in the app's result. The alternative is to leave the connection failed. If no answer comes, the executor ships the recommendation.
2. **Search the layer that carries a pour on a two-layer board?** Recommendation: yes (it is how a designer routes such a board; the verify step already refuses a track that cuts the pour off from its net). Without an answer: yes.

## R0b One result, a phase on screen, a cancel that works

Package: [R0b-router-result-progress-cancel.md](R0b-router-result-progress-cancel.md)

1. **Default limit for agent calls.** `max_seconds` defaults to 0 in the engine so that the command stays deterministic. Recommendation: the MCP and CLI front ends do not add a default either, but the tool text tells an agent to pass `max_seconds` on boards with more than about 100 open connections and to read `stopped`. The alternative is a default of 300 s on the agent path only (R0e would set it). Without an answer: no default.
2. **Does a first Stop keep the checked part?** Recommendation: yes (it is today's behaviour: "Stopped: N connections routed" keeps the partial result), with a second Stop that drops everything. Without an answer: as recommended.

## R0c The autoroute panel: scope, options, preview, per-net keep

Package: [R0c-router-panel.md](R0c-router-panel.md)

1. **Default of "Route differential pairs together".** Recommendation: off until the next search core makes pair routing reliable (today 3 of 4 on the StickHub pair set, 41 to 92 s). The label says it is slower and may not couple every pair. If a pair is in scope and the option is off, the "What the router found" row says "routed as separate nets". Without an answer: off.
2. **Default of "Show the routes before keeping them".** Recommendation: on. A run is a thing the user then reviews; the card shows the cost in one click. The choice is remembered for the session. Without an answer: on.
3. **Esc in the review does nothing.** Recommendation: as written, so that a stray key cannot drop a result that took minutes; Discard is a button and `mod+backspace`. Without an answer: as written.

## R0d Honest router numbers: the kept runs and the release notes written from them

Package: [R0d-router-honest-numbers.md](R0d-router-honest-numbers.md)

1. **Which machine's numbers are published.** Recommendation: the Windows PC with the `perf` build, named in the table (as the audit's numbers were), `xl` boards reported as "stopped at the time limit" with what was reached if they do not finish. The Mac numbers are indicative only (debug build, a working laptop). Without an answer: as recommended.
2. **Whether `xl` (Jetson, vme-wren) goes in the release table at all.** Recommendation: yes, as rows that show the limit honestly (completion within the time limit); leaving the two largest boards out would repeat the problem of the present notes. Without an answer: included.

## R0e What an autoroute left open reaches the agent, the CLI and the user

Package: [R0e-router-result-reaches-agent-cli-user.md](R0e-router-result-reaches-agent-cli-user.md)

1. **Lock the board during a run, or merge the result into an edited board?** Recommendation: lock (this package). A merge would verify the result against the new board and drop what the edit broke; it is a later feature (about 600 lines) and worth building only if users complain that the lock is in their way. Without an answer: lock.
2. **A default time limit for runs started from the CLI.** Recommendation: none; the CLI prints progress and the user can Ctrl-C (the board is untouched). Without an answer: none.

## R1-S1a Same input gives the same file; a pair breach cannot loop; tuned copper is verified

Package: [R1-S1a-determinism-and-pair-soundness.md](R1-S1a-determinism-and-pair-soundness.md)

1. **Deterministic ids or random ids with a canonical order** (spec section 9, question 1). Recommendation: deterministic ids. The file is byte-identical, a version-control diff of two runs is empty, and KiCad accepts any valid id. The cost: a track added by two different runs in separate boards can carry the same id (the fingerprint makes this unlikely inside one board and it cannot matter across boards). Default if no answer: deterministic ids, as written above. With the other choice, `canonical` only sorts: R24 is then tested on the file with `(uuid ...)` tokens removed and the tracks sorted by geometry, and the user-facing claim becomes "same copper", not "same file".

## R1-S2d Head to head with Freerouting, and a blind pack for a human to judge

Package: [R1-S2d-head-to-head-and-review-pack.md](R1-S2d-head-to-head-and-review-pack.md)

1. **The jar and the Java runtime.** The head to head needs `freerouting-2.6.0.jar` and a real Java runtime on the machine that runs it. Recommendation: the owner downloads the jar once from the project's release page into `~/kelvin-build/freerouting/`, outside the repository, and the nightly job runs on the Mac only. Default if no answer: the runner and the pack are built and tested, the table rows `vs_freerouting.*` stay `n/a` in the ledger, and the stage sign-off lists the head to head as not run.
2. **Who reviews the pack.** Recommendation: the owner plus two outside engineers, blind. Default if no answer: the owner alone; the sign-off says "one reviewer".

## R1-gate Who runs the router suite, on which machine, how long it takes, and what blocks a merge

Package: [R1-gate.md](R1-gate.md)

1. **Which machine publishes the numbers.** Recommendation: the Windows PC, `perf` build; the Mac for everything that does not depend on speed. Default without an answer: the PC, as stated.
2. **Who arranges the human judges** for the stage B pack (R1-S2d). Recommendation: the owner and two engineers of the owner's choosing; default without an answer: the stage B sign-off waits, and the release notes carry no keepability claim.
3. **Whether a stage ships when a stage row is red on the authoritative machine but green on the Mac.** Recommendation: it does not ship; the row is moved to the next stage only by the orchestrator with the owner's yes, and the release notes then do not claim it.

## R1-S4a The router knows what each net is for: power, ground, pairs, clocks, buses, decoupling

Package: [R1-S4a-intent-core.md](R1-S4a-intent-core.md)

1. **Board without a schematic** (spec section 9, question 2). Recommendation: infer from the board alone, mark every result `board_only` with the confidence it earns, apply hard effects only at 0.80 or more (which a board-only inference rarely reaches; the pin types come from the schematic). Default without an answer: as recommended.
2. **Who signs the labels.** Spec 10.2 asks for one independent working hardware engineer from the owner's pool to review and sign off the label diffs before they freeze (`reviewed_by`), about 1,500 labels on twelve boards, most of them from rules. Recommendation: yes; the engineer reads the 150 hand labels of the two big boards and a 20-row sample of each other board (about 400 rows, 1 to 2 hours). Default without an answer: the labelling agent's labels freeze with `reviewed_by = "unreviewed"`, the gate still runs, and the release notes do not quote the percentages.

## R1-S4b Analog, switch node, high voltage and RF nets are named, and the intent sets widths and spacing

Package: [R1-S4b-intent-classes-and-sizing.md](R1-S4b-intent-classes-and-sizing.md)

1. **High-voltage strictness** (spec section 9, question 4). Recommendation (adopted above): hard at confidence 0.90 or an explicit rule, a blocking confirmation at 0.60 to 0.89. Default without an answer: as recommended.
2. **The default current of a rail with no cue**: 1.0 A (spec Algorithm 1). A wrong guess makes a thin power track on a 3 A rail. Recommendation: keep 1.0 A but mark the net `soft` and list it in the table as "default current", so the user sees the guess; the intent table of R1-S11b has the field to correct it.

## R1-S11a The agent's contract for a whole-board autoroute: intent as data, a job it can poll and stop, a result it can page

Package: [R1-S11a-agent-contract.md](R1-S11a-agent-contract.md)

1. **Confirm the mapping** of the five verbs (above) or ask for the spec's names and job ids, which costs an alias layer and a second id scheme. Recommendation: keep the mapping. Default without an answer: the mapping.

## R1-S11b The app shows what the router understood, draws the clean part while it runs, and lets the user fix and keep

Package: [R1-S11b-app-panel.md](R1-S11b-app-panel.md)

1. **Repair without a review** (step 7). Recommendation: keep it as one undo step with a toast; default without an answer: as recommended.

## S3a Plugin consent, trust and sandbox edges

Package: [S3a-plugin-trust-and-sandbox.md](S3a-plugin-trust-and-sandbox.md)

1. Should design-only project JS plugins run without a prompt? Recommendation: yes (the table above). Default if no answer: as recommended. The stricter alternative (trust for every project plugin) is a one-line change in `needs_trust` and costs the agent its sandboxed plugin loop (`plugin test` would refuse until the user trusts each scaffolded plugin).
2. Should a project plugin be allowed to replace a built-in? Recommendation: no. Default: no, as in step 7.

## S3b IPC API server: connections, tabs, size, timeouts and panics

Package: [S3b-api-server-robustness.md](S3b-api-server-robustness.md)

1. The per-connection commit and, if the cap exceeds KiCad's, the larger message cap, are deviations from KiCad and need the orchestrator's ruling under AGENTS.md. Recommendation: allow both. Default: write both entries, ship the per-connection commit (it only changes what happens after a disconnect or with a name clash), keep the cap at KiCad's value until ruled.

## S3c IPC API: ranges, text attributes and ids

Package: [S3c-api-correctness.md](S3c-api-correctness.md)

1. API-10 changes responses relative to KiCad (which, as far as I recall, answers with the id it parsed, nil for garbage). Recommendation: echo the client's text, because a client cannot act on a random uuid and a nil uuid collapses several bad ids into one. Default if no answer: implement as in step 4 and put the entry under "For the orchestrator" in the progress file; do not edit `docs/deviations.md` until it is ruled.

## S4a Argument layer and coordinate range

Package: [S4a-argument-layer-and-coordinate-range.md](S4a-argument-layer-and-coordinate-range.md)

1. The working limit, 1,073,741,823 nm (about 1.07 m). Recommendation: this value, because KiCad uses it, it leaves room for sums of two coordinates in `i32`, and no PCB approaches it. Default if no answer: as written.
2. The caps 10,000 places and 10,000 cells. Recommendation: as written. Default: as written.

## S4b Argument validation sweep

Package: [S4b-argument-validation-sweep.md](S4b-argument-validation-sweep.md)

1. The unit rule: numbers in position arguments are always nanometres, a number whose absolute value is between 1 and 999 is refused as probably millimetres, millimetres are written as a string with a unit (`"12.5mm"`). Recommendation: this rule, in every command, in `near` (S4c) and in `zonesAt` (step 10). It means that a caller that passed `near: [50, 30]` meaning millimetres gets an error with the fix in its text instead of a wrong placement. Default if no answer: as written.
2. ENGE-12: if KiCad keeps the label text when it cannot increment, refusing the repeat is a deviation. Recommendation: refuse (a silent short between two labels loses the user's work). Default: keep KiCad's behaviour until the orchestrator rules, and write the case under "For the orchestrator".

## S4c Design rules from the open design, and near placement

Package: [S4c-rules-from-the-open-design.md](S4c-rules-from-the-open-design.md)

1. The unit rule for `near` (and `zonesAt`): numbers are nanometres, small numbers refused. Recommendation and default: as in S4b, Owner decision 1. Both packages implement the same rule; if the owner answers differently, both change.

## S5b Dialog lifecycle

Package: [S5b-dialog-lifecycle.md](S5b-dialog-lifecycle.md)

1. Should Cancel in the Zone Manager undo the refills it started at all? The code does today (by count), so step 1 keeps it for the case where the dialog owns the top of the undo stack. A fill is derived data and slow to compute; KiCad's dialog may keep fills. Recommendation: keep today's behaviour as described in step 1 (least change to what users see), and look at `D:/kelvin/ref/kicad/pcbnew/zone_manager/dialog_zone_manager.cpp` (`OnCancel`, the refill button handler) while doing it; if KiCad keeps the fill on Cancel, follow KiCad and delete `cancelled` for refills. Default if no answer: step 1 as written.

## T2a KiCad's shifted-symbol keys work, and a veteran's first launch uses their keys

Package: [T2a-kicad-symbol-keys-and-veteran-default.md](T2a-kicad-symbol-keys-and-veteran-default.md)

1. Default keymap when nothing has been chosen and a `user.hotkeys` exists. Recommendation: KiCad keys (step 2); `Alt+K` switches back. If the answer is no, skip step 2. Default if no answer: step 2 is built.

## T2c The hand: scroll that zooms, keys on the hovered item, double-click that opens the item

Package: [T2c-mouse-trackpad-and-hover.md](T2c-mouse-trackpad-and-hover.md)

1. Should a double-click on a schematic symbol, label, text or line open a modal Symbol/Label/Text/Line Properties dialog as in KiCad? Recommendation: no. `docs/design-bar.md` section 2 says "Inline comes before modal. Properties change in the inspector". This package makes `E` and double-click open the same focused panel, so the veteran's hand works and the edits are live. Cost of yes: four new dialogs (L, one package each). Default if no answer: no dialogs; the "what differs from KiCad" list (T2b) gets one line.
2. Default of the scroll switch for a fresh user with no KiCad settings. Recommendation: keep today's (two-finger pans). Default if no answer: that.

## T3d The palette and the menus use one name for one command

Package: [T3d-palette-and-menu-agree.md](T3d-palette-and-menu-agree.md)

1. The `unreachable` engine commands from step 5: build an entry, or leave them as agent-only. Recommendation: leave them; the palette form still runs them. Default if no answer: leave.

## U0a Scene contract, the sweep gate and the grade scale

Package: [U0a-scene-gate-and-grades.md](U0a-scene-gate-and-grades.md)

1. Where the sweep runs. Recommendation: on the Mac (the audit's runs, ngspice and KiCad's 3D models are on the Mac, `--snap` is proven there) and on the PC for the engine-only scenes. Default if no answer: the check runs on whatever machine it is started on and prints the machine's name in its report; the simulator and 3D scenes report "skipped: no library" loudly and the check fails unless `--allow-skip` is passed.

## U0b Seeds: a Git repository, two revisions, recent projects, an autosave file

Package: [U0b-seeds-git-compare-manager.md](U0b-seeds-git-compare-manager.md)

_None._

## U0c Seeds: a working simulator, the 3D models, the machine

Package: [U0c-seeds-simulator-3d-machine.md](U0c-seeds-simulator-3d-machine.md)

1. Is the sweep machine the Mac? Recommendation: yes for the simulator and 3D scenes (the audit's Mac has both libraries). Default: the check skips them loudly on a machine without the libraries.

## U0d Seeds: the sheet, symbol, footprint and drawing sheet scenes that stage nothing

Package: [U0d-seeds-sheet-symbol-footprint.md](U0d-seeds-sheet-symbol-footprint.md)

_None._

## U0e Seeds: the board, Gerber, rule editor, plugin and dialog scenes that stage nothing, and the zoom of the rest

Package: [U0e-seeds-board-gerber-rules-plugins.md](U0e-seeds-board-gerber-rules-plugins.md)

1. Delete the ten duplicate `rule-editor-new-*` scenes? Recommendation: yes. If the owner wants one scene per constraint with the rule just created, the default is: they are deleted and the `overlay-*` scene is the one per constraint.

## U0f The bar, written down: section 8 of `docs/design-bar.md`

Package: [U0f-design-bar-measured.md](U0f-design-bar-measured.md)

_None._

## U1a One dialog shell: size, scroll, pinned footer, close, primary that follows validity

Package: [U1a-dialog-shell.md](U1a-dialog-shell.md)

1. Should a dry run that finds nothing to do disable the primary? Recommendation: yes ("Nothing would change."), because a live button next to "No changes." is the audit's UIT-07. Default if no answer: yes.
2. Should "Esc closes the dialog" ask before discarding typed values? Recommendation: no (the design bar: input is never lost, and values are remembered by the form); default: Esc closes as it does today.

## U1b Move the 22 simple hand-built dialogs onto the shell

Package: [U1b-migrate-simple-dialogs.md](U1b-migrate-simple-dialogs.md)

_None._

## U1c Move the 21 table and sidebar dialog frames onto the shell

Package: [U1c-migrate-wide-dialogs.md](U1c-migrate-wide-dialogs.md)

_None._

## U1d No dialog opens over a dialog: steps, side panes, popovers and sections

Package: [U1d-dialog-over-dialog.md](U1d-dialog-over-dialog.md)

1. Is the Plugin and Content Manager's progress a panel in the manager (recommended) or a toast-sized job card (the feedback system of W4A)? Default if no answer: the panel in the manager, because a download needs a Cancel next to what it downloads.

## U1e A properties dialog and the inspector no longer edit the same object at once

Package: [U1e-one-editor-per-object.md](U1e-one-editor-per-object.md)

1. Keep the properties dialogs, lock the inspector (this plan) or delete the dialogs for the objects that the inspector fully covers (the examiners' proposal UI-b3-32)? Recommendation: keep and lock, because `E` and double-click open these dialogs in KiCad and the owner's goal is that a KiCad hand finds everything. Default if no answer: keep and lock.

## U2a Text that is cut and paths that are typed: one `cut` rule and one path field

Package: [U2a-text-and-paths.md](U2a-text-and-paths.md)

1. Home form in the field: `~/x` or the full path? Recommendation: `~/x` when not focused, full path when focused and on hover. A user who works across several users or a shared machine sees the real path as soon as they click.

## U2i The sweep: every cut line gets its tooltip

Package: [U2i-truncation-sweep.md](U2i-truncation-sweep.md)

_None._

## U2b Control states you can tell apart: selected, hover, disabled, read-only, edited, focus

Package: [U2b-state-ladder.md](U2b-state-ladder.md)

1. The audit calls the three washes (0.04, 0.07, 0.09) inseparable; the approved mockup uses exactly those values and no accent on chrome. This plan keeps the owner's values and separates the states by weight, structure and the single gliding highlight, with no hue. Recommendation: keep. If the owner finds selection too quiet in the real app, raise `active` to 0.09 and `pressed` to 0.12 (two token values), not a colour.

## U2c One checkbox, one radio, one switch

Package: [U2c-check-radio-switch.md](U2c-check-radio-switch.md)

_None._

## U2d Scroll regions that show there is more

Package: [U2d-scroll-cue.md](U2d-scroll-cue.md)

1. Scroll bars at rest on every platform in lists, tables and dialog bodies? Recommendation: yes (the audit's finding is that a user cannot tell a list has more rows). A user who prefers the system look sets "automatic" in Preferences.

## U2e Confirm dialogs and destructive buttons that cannot be mistaken

Package: [U2e-confirm-family.md](U2e-confirm-family.md)

1. Enter on a destructive default: KiCad's unsaved-changes dialog defaults to the first button. Recommendation: no default on a destructive reply, with a deviation entry (the rule of AGENTS.md allows it where KiCad's behaviour loses the user's work). The other option, to keep KiCad's default exactly, keeps the audit's fault.

## U2f Numbers, units and net names that read the same everywhere

Package: [U2f-numbers-units-names.md](U2f-numbers-units-names.md)

1. The audit asks for "mm with at most three decimals and no trailing zeros". KiCad's PCB dialogs show four decimals (`0.1524 mm`), and Kelvin ports that. Recommendation: keep KiCad's digits. A KiCad user checks Kelvin against KiCad number by number; a different rounding makes every comparison a question. The fault is the inconsistency, which this package removes.

## U2g Long work shows progress, and active modes are named

Package: [U2g-progress-and-modes.md](U2g-progress-and-modes.md)

_None._

## U2h Menus that open where they should, and toolbars that name their tools

Package: [U2h-menus-and-toolbars.md](U2h-menus-and-toolbars.md)

1. Drop toolbar duplicates from context menus? Recommendation: no. KiCad users find actions by habit in both places; separators and marks fix the length problem without removing an item.

## U2j Motion: the approved table, as tokens, applied to every part

Package: [U2j-motion-tokens.md](U2j-motion-tokens.md)

_None._

## U3a The copy table: every app string the sweep marked, replaced

Package: [U3a-copy-table-app.md](U3a-copy-table-app.md)

_None._

## U3e The copy table, engine and agent rows

Package: [U3e-copy-table-engine-and-ax.md](U3e-copy-table-engine-and-ax.md)

_None._

## U3d Key names by platform: no "Ctrl", "Alt" or "Cmd+" in a string

Package: [U3d-platform-key-names.md](U3d-platform-key-names.md)

_None._

## U3b The glossary is a check: `cargo xtask words`

Package: [U3b-glossary-check.md](U3b-glossary-check.md)

2. Sentence case (the owner's bar, U0f) and the glossary's Title Case for KiCad's menu items, buttons and dialog titles: no conflict is created by this plan. The approved mockup mixes them the same way ("Search or run a command", "Run DRC", "Layer Presets"): Kelvin's own sentences are sentence case, KiCad's own names keep KiCad's capitals (glossary Rules). The scanner enforces the glossary as written. Recommendation: keep.

## U3c Engine words out of the labels, and errors that say what to do

Package: [U3c-display-names-and-errors.md](U3c-display-names-and-errors.md)

1. Keep the palette's "Engine · …" tag, drop the "Engine command" header in forms? Recommendation: yes. The tag ranks agent-only commands below human ones in the palette (the glossary's reason); inside a form it only names the machinery.

## U4a Previews, carried ghosts and point-editor handles you can see

Package: [U4a-canvas-previews-and-handles.md](U4a-canvas-previews-and-handles.md)

_None._

## U4b Text that does not collide, and fit that includes the text

Package: [U4b-canvas-text-and-fit.md](U4b-canvas-text-and-fit.md)

_None._

## U4c1 Board: drawing, placing, arrays, zones

Package: [U4c1-board-drawing-and-placing.md](U4c1-board-drawing-and-placing.md)

_None._

## U4c2 Board: routing, tuning, measuring

Package: [U4c2-board-routing-and-tuning.md](U4c2-board-routing-and-tuning.md)

_None._

## U4c3 Board: inspector and multi-selection

Package: [U4c3-board-inspector-and-selection.md](U4c3-board-inspector-and-selection.md)

_None._

## U4d Schematic screens

Package: [U4d-schematic-screens.md](U4d-schematic-screens.md)

_None._

## U4e Symbol editor, pin table, fields table

Package: [U4e-symbol-editor-and-tables.md](U4e-symbol-editor-and-tables.md)

_None._

## U4f Footprint editor, wizard, pad table

Package: [U4f-footprint-editor.md](U4f-footprint-editor.md)

_None._

## U4g Gerber viewer

Package: [U4g-gerber-viewer.md](U4g-gerber-viewer.md)

_None._

## U4h 3D viewer and its dialogs

Package: [U4h-viewer-3d.md](U4h-viewer-3d.md)

_None._

## U4i Simulator, probe, tuner, measurements (and finding ngspice on a Mac)

Package: [U4i-simulator.md](U4i-simulator.md)

_None._

## U4j Version control panel and the symbol and footprint compare

Package: [U4j-vcs-and-compare.md](U4j-vcs-and-compare.md)

_None._

## U4k1 Board Setup and Schematic Setup

Package: [U4k1-setup-dialogs.md](U4k1-setup-dialogs.md)

_None._

## U4k2 Rule editor and custom rules

Package: [U4k2-rule-editor.md](U4k2-rule-editor.md)

_None._

## U4l Preferences pages

Package: [U4l-preferences.md](U4l-preferences.md)

_None._

## U4m Import, export, plot, print, BOM and jobs

Package: [U4m-import-export-and-outputs.md](U4m-import-export-and-outputs.md)

_None._

## U4n Plugins, console, remote symbols, database library

Package: [U4n-plugins-console-and-remote.md](U4n-plugins-console-and-remote.md)

_None._

## U4o Project manager, welcome, calculators, language

Package: [U4o-project-manager-palette-about.md](U4o-project-manager-palette-about.md)

_None._

## U5 Dark theme, small windows, wide windows

Package: [U5-dark-small-wide.md](U5-dark-small-wide.md)

1. Dark primary: inverted ink pair (near-white fill, dark text), or a saturated accent fill with white text? Recommendation: the inverted pair. It is the light theme's rule turned over, so one sentence describes both ("the primary button is the strongest filled control") and no hue is needed for it.
2. The dark accent hue: porcelain orange or the current sky blue? Recommendation: orange in both themes (the audit's UIT-12 asks for one hue). The cold palette is then orange-accented; if the owner wants a blue dark theme, the answer to question 1 changes too.

## W1A Title bar and the frame function of the approved window

Package: [W1A-title-bar-and-frame.md](W1A-title-bar-and-frame.md)

- **Project switching without tabs.** Decision taken in this package: the project menu under the title; no second row of tabs, not even with two projects open. Reason: a second row costs 28 pt of canvas height as soon as a second project opens and makes the bar's height change (the whole free rectangle refits) when the user opens a project; two open projects are the exception (each is a full engine in memory, shown as a "MB" note today), the menu is one click plus one click, `NextTab` and `PreviousTab` still step through them, and the chevron dot warns when the project not in view needs attention. The alternative, a tab row only while more than one project is open, is about 120 lines more in `titlebar.rs` and the layout test; it can be added later without touching anything else. Default if no answer: the menu only.

## W1B Native macOS menu bar

Package: [W1B-native-menu-bar.md](W1B-native-menu-bar.md)

- **Replacement chords.** Recommendation: Route Corner 45 `Alt+W`, Move Individually `Alt+M`, Cycle Arc Edit Mode `Alt+Shift+Space` on macOS only. Default if no answer: these.

## W3A Docks: sidebar, inspector, bottom dock, free rectangle, refit

Package: [W3A-docked-panels.md](W3A-docked-panels.md)

- **A chord for the new `ToggleLeftDock` and `ToggleBottomDock`.** Recommendation: none; `Alt+L`, `Alt+I` and `Alt+C` already do the work in the editors that matter, and a new chord must pass the keymap conflict test and T2b's key review. Default if no answer: no chord.
- **Refit only when the camera is at its fit.** Recommendation: yes (step 2). Default if no answer: yes.
- **Focus mode keeps the bar and the strip.** Recommendation: yes, as `window-focus.png`; it drops the old behaviour of hiding the strips too. Default if no answer: as the picture.

## W3B The Checks tab in the bottom dock

Package: [W3B-checks-panel.md](W3B-checks-panel.md)

- **Three kinds in the header, no page tabs.** The approved header shows DRC, ERC and Parity; the code has four DRC pages. Recommendation: Violations and Unconnected share the DRC list as two groups, Parity is the third segment, Ignored is the chip (step 2). Default if no answer: as written.

## W4A One feedback system

Package: [W4A-one-feedback-system.md](W4A-one-feedback-system.md)

- **The History scrubber moves from a floating pill to the rail's last-action slot with a popover.** The owner's mockup shows the last action in the rail ("Fill all zones  You  Cmd+Z"); the scrubber is what opens from it. Recommendation: yes. The scrubber is the agent-native timeline (`docs/plans/2026-11-16-agent-native-eda.md`), and it should stay one click away, but a pill that is always over the board's lower edge is the most repeated overlap in the audit (UI-b3-05, UI-b6-39). Default if no answer: slot and popover.

## W5A Split view model: any two of Board, Schematic and 3D

Package: [W5A-split-view-model.md](W5A-split-view-model.md)

- **Which pairs.** Recommendation: the three views of the one document (Schematic, Board, 3D), any two. The Footprint editor beside the board is the pair a veteran asks for next (VET-06) and is not cheap (see "Why Gerber, Footprint and Symbol are not in this release's split"). Default if no answer: the three-view set.
- **Choosing an editor in a split replaces the focused half.** Recommendation: yes (step 3). Default if no answer: yes.

## W5B Split view in the approved frame

Package: [W5B-split-view-in-the-frame.md](W5B-split-view-in-the-frame.md)

- **Docks do not resize when the focus moves between halves.** Recommendation: yes (step 3); the alternative, each editor's own layout, makes both halves jump at every click. Default if no answer: shared layout.
- **The split control sits in the right cluster, not beside the editor switch.** Recommendation: yes; it keeps the switch centred as in the mockup. Default if no answer: right cluster.

## W5C Split view: keys between halves, memory per project, probing

Package: [W5C-split-view-keys-memory-and-probing.md](W5C-split-view-keys-memory-and-probing.md)

- **Chords for moving between halves.** Recommendation: `Cmd+Alt+Left` and `Cmd+Alt+Right`. Default if no answer: these, after the conflict test.

## W5D Pop an editor out into its own window (optional, not in the first release)

Package: [W5D-pop-out-editor-window.md](W5D-pop-out-editor-window.md)

- **Build it at all.** Recommendation: not in the first release; spike the read-only 3D window after release if two-display users ask. Default if no answer: not built.
