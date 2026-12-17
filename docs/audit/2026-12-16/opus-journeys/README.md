# Agent journeys on v02 after the token changes

Opus 5.5, 16 December 2026. Independent challenge of the shared, uncommitted v02 tree, written after [token-results.md](../token-results.md), [neon-tokens.md](../neon-tokens.md) and [opus-tokens.md](../opus-tokens.md).

**Verdict.** The remaining extra turns come from replies that hand the model work the engine already knows how to finish. The save gate asks again for rule changes the agent saw one call earlier. It checks pours that it did not refill. A build leaves silk warnings that one tidy call clears. A job with a 180 s limit returns at 45 s. A save cannot carry its export. On the two latest builds (`ec1063a7` at 21:34 and `3af9d979` at 21:39), 10 of the 13 finding checks still reproduce, and both controls pass. Each fix below keys on the kind of hold, not on a benchmark task, so it removes the same turn on tasks nobody has traced.

Three of my earlier findings were fixed by another session while I worked, and the checks record that. The fab folder check now finds the delivery subfolder. `kelvin.tryLabels` no longer rejects a far label for an old silk overlap whose marker moved. A rules-only hold no longer suggests render and undo.

## Results on the current build

[findings.py](findings.py) runs each journey against a real `kelvin mcp` process with isolated settings and prints `reproduces: true` while the friction exists. A fix flips the check to `false`, so the suite doubles as a regression test. The numbers below are from `ec1063a7` ([observed-ec1063a7.json](observed-ec1063a7.json)). The suite reran on `3af9d979` with the same outcome for every check ([observed-3af9d979.json](observed-3af9d979.json)). [observed-d32ac243.json](observed-d32ac243.json) is the same suite six minutes earlier, before the 21:31 fixes.

| Check | Journey | Reproduces | Forced calls | Observed |
|---|---|---|---:|---|
| `rule_approval` | build with holes, route, pour, save | yes | 1 | save held for the build's own 2 rule rows; the id from the build is refused beside code; blanket `accept: ["rules"]` saves in one call |
| `stale_fill` | move R1 1 mm on `pic_programmer`, save | yes | 1 | 5 errors, 4 of them pour spots with `zones: as_filled`; after `zone.fill`, 1 real error |
| `build_silk` | build, then the guide's tidy call | yes | 1 | `refs: ["H1","H2"]` leaves `silk_overlap:3`; tidy without `refs` leaves no warnings |
| `default_wait` | route a stripped board with `limit: 180` | yes | 1 | `state: running` at 45.0 s; the poll ends 78 s later at 83 of 86 with three `plane_split` failures, and the hints say render and undo |
| `code_and_plan` | set the revision, save, export STEP | yes | 1 | "do takes one of code, plan, setup, plugin or undo; got code and plan" |
| `title_block` | `board.set_title_block({revision: 'E'})` | yes | 0, data loss | the title is cleared; the reply says only `settings: 1` |
| `git_first_commit` | `vcs.init` then `vcs.commit {message}` | yes | 1 | "Nothing to commit: no staged change"; `vcs.status` reports `files_written[14]` |
| `undo_after_noop` | build and route the lamp, retry the route, undo | yes | 0, work lost until redo | the retry routes nothing and its reply has no `changes`; the undo removes 113 items, the whole build and route |
| `lookup_gaps` | resolve `Switch:SW_Push`; render a created part by its symbol name | yes | 1 to 2 | `needs_footprint` with no candidates; "no footprint kelvin-parts:OPA_SO8" |
| `level_split` | AC analysis of `sallen_key` | yes | 1 | MCP: `needs level all`; shell `kelvin sch sim` runs; `--brief` is "Unknown argument" |
| `label_identity` | `tryLabels` with a label far from all silk | fixed at 21:31 | 0 | accepted; on `d32ac243` it was rejected for `SW1 reference` and `U1 line, R2 reference` |
| `hint_direction` | hints on a rules-only hold | fixed for this hold | 0 | no render or undo hint; still present after a build and after a stopped route |
| `deliver_folder` | deliver to `fab`, then check `fab` | fixed | 0 | `kelvin.fab.check({folder: 'fab'})` finds `fab/kicad-<id>`, `ok: true` |
| `rails_build` | build with `rails` (control) | no | 0 | 16 power symbols, 0 ERC errors, one call |
| `review_one_call` | four injected faults on `video` (control) | no | 0 | one `kelvin.inspect({refill: true})`, 3,687 B, finds all four |

"Forced calls" counts calls that exist only because of the friction, for a scripted agent that follows the shipped guide. A model can spend more than this minimum.

## Where the turns go

Cache reads dominate cost, and each extra model response rereads the whole conversation. The 16 December pilot used 80 responses against KiCad's 46, and board design was 96% of the token gap ([access-pilot-1216.md](../../../progress/access-pilot-1216.md)). Its field logger spent 5 responses on zones, 7 on labels, 16 on placement and routing, 5 on delivery and 12 on power symbols. Setup "approved the returned rule changes separately".

Those transcripts are on the PC and I could not read them. The 30 sessions of 13 December (build `b59a32e3c`, 1,327 calls) are on this Mac. [patterns.py](patterns.py) splits each response's cache reads equally among its calls ([patterns-1213.json](patterns-1213.json)):

| Design phase, 16 Kelvin sessions | Calls | Cache reads | Share |
|---|---:|---:|---:|
| search | 225 | 6,706,595 | 16.2% |
| read (find, inspect, connections) | 109 | 5,161,697 | 12.4% |
| silk and labels | 74 | 4,569,104 | 11.0% |
| route | 81 | 4,064,081 | 9.8% |
| render | 102 | 3,878,301 | 9.3% |
| zone | 66 | 3,844,315 | 9.3% |
| Bash, 80 of them reading KiCad, Gerber or CSV files | 113 | 3,794,047 | 9.1% |
| check | 45 | 2,063,205 | 5.0% |

The same transcripts show the habits that the replies taught: `zone.fill` in 114 design scripts, a full `kelvin.drc()` in 205 scripts (187 of them in the same script as the edit, which the `do` reply already verifies), 13 held `rules_changed` replies, 7 of them answered with blanket `accept: ["rules"]`, 14 job polls, router options tried one response at a time with 9 route-then-undo pairs, and 21 scripts over 600 B that compute geometry or connectivity by hand. Search is the largest phase; [Neon's journey audit](../neon-journeys/README.md) measures its recall, so I do not repeat that here.

## Findings, highest impact first

### 1. Approve rule changes by content, in the same call as the edit

A build with `holes: 2` reports two rule rows, the `check_settings` of the holes it placed, with `before: null` and a `rule_id`. The next save is held anyway:

```text
call 1  do {path, create: true, code: build(spec)}           -> rule_diff[2], rule_id: rules-b994…
call 2  do {save: true, code: autoroute + add_zone + fill}   -> persisted: false, no: rules_changed, rule_id: rules-7ab1…
call 3  do {save: true, expected_rules: "rules-7ab1…"}       -> persisted: true      (forced)
```

Sending the first id with call 2 is refused: "do: use the returned rule_id in a save-only call. Do not repeat the edit." The exact array may ride with code, but on the second build that meant copying 464 B of UUID paths. Blanket `accept: ["rules"]` rides with code and saves in one call. The reviewed path costs a turn and the unreviewed path costs none. On 13 December, the next `do` after 13 held `rules_changed` replies used the blanket form 7 times and an exact approval never; the other 6 inspected, undid or kept editing.

The cause is the binding. `rule_id` hashes `[project, revision, diff]` and keeps one offer ([saving.rs:132-144](../../../../crates/ax/src/do_tool/saving.rs)). Every edit bumps the revision, so the id from the build is stale by the save. `validate` then refuses an id next to `code`, `plan`, `plugin`, `checkpoint` or `undo` (lines 152-156).

**Proposed.** Store each offer as `id -> (project, diff)`. At save, accept the id when the actual diff `matches` the stored diff; `matches` already exists at line 127. Allow the id beside `code`. Any extra rule change makes the diffs differ, which holds the save with `RuleMismatch` and writes nothing. Then drop `accept: ["rules"]` from the agent `do` surface, because the content-bound id covers every legitimate use. Two calls instead of three, and the cheap path becomes the reviewed one.

The handoff says "Keep rule approvals bound to the reviewed revision." The save already compares the complete actual diff with the approved one, so the revision adds no check that diff equality lacks. Its only effect is the extra response and the incentive to use the blanket form.

**Tests.** (a) The build's id with a route-and-pour edit persists in one call. (b) The same id with an edit that also adds a net class is held with `RuleMismatch`, and the board and project files keep their bytes. (c) An id offered for another project is refused. (d) In an attached session, a rule change made in the app between offer and save holds the save. (e) `accept: ["rules"]` on the agent surface is refused with a message that names `expected_rules`.

### 2. Refill the pours an edit touched before the gate counts errors

Moving R1 by 1 mm on a copy of `pic_programmer` and saving is refused with five new errors: clearance and solder mask bridge between R1's pads and `zone GND bottom_layer` (four spots) and a courtyard overlap with D2 (one). The coverage line says `zones: as_filled`. The three hints are render violation 1, `kelvin.drc.local` around R1 and undo; none mentions a refill. One `zone.fill` call clears the four pour spots (`since_previous: resolved 4`) and leaves the real overlap. Agents learned this: 114 design scripts on 13 December contain `zone.fill`, and the zone phase took 9.3% of design cache reads.

**Proposed.** Before the gate counts new errors, refill the zones whose area or clearance the edit changed. Put the refill in the same undo step, and report it as `refilled: ["GND bottom_layer"]` under `verify.drc.coverage`. The saved file then matches what the gate checked, which a stale fill on disk does not. A refill that fails holds the save and names the zone. With this, the first reply names only the courtyard overlap, so the agent goes straight to the real fix: 2 calls instead of 3, and no fill boilerplate in scripts.

**Tests.** The R1 move reply lists only `courtyards_overlap`. `do {undo: "undo"}` restores both the footprint and the zone fill to the original bytes. An edit far from every zone triggers no refill and keeps its timing.

### 3. Let build tidy the silk of the parts it placed

After the lamp build, the design page tells the agent to tidy `refs: ["H1","H2"]`. That clears the two hole references but leaves `silk_overlap:3` on parts the build placed. `board.tidy_silkscreen` without `refs` moves seven reference fields and leaves no warnings. On 13 December silk and labels took 11.0% of design cache reads. In the 16 December pilot, labels took 7 responses and 809,562 cache reads, and the grader still allowed two silk edge warnings and one silk over copper warning.

**Proposed.** `kelvin.build` runs the tidy on the footprints it placed and reports `silk: {moved: 7, left: 0}`. The guide's example drops `refs`. Parts that the user placed keep their field positions.

**Tests.** The build reply shows zero silk warnings for the lamp spec. A board with a user-placed part next to the build area keeps that part's reference position exactly.

### 4. Wait until the limit the caller set, and stop suggesting undo after kept work

On a copy of `pic_programmer` with all 370 segments and 6 vias removed, `do {save: true, limit: 180, code: autoroute {max_seconds: 120, retry: true}}` returns after 45.0 s with `state: running` and `phase: Routing 74 of 86`. The default wait is 45 s even when the call names a limit (`WAIT_SECONDS`, [jobs.rs:16](../../../../crates/cli/src/jobs.rs)). The forced poll returns 78 s later: stopped at the time limit with 83 of 86 routed and three `plane_split` failures ("the route would cut a zone of GND off from its net"), held as `route_stopped`. Its hints are `render {violation: 2}` and `do {undo: "undo"}`. Undo would discard 83 checked connections. The router's own proposal sits lower in the same reply, under `autoroute.open_by.next`: `board.autoroute {nets: ["/VPP{slash}MCLR", "Net-(R8-Pad1)"], retry: true}`. On the first build, the same call with `wait: 240` returned the final state in one reply after 127 s. A route that finishes with failures, rather than stopping on time, already gets a better hint: a render of the failure box with the ratsnest.

**Proposed.** When a call gives `limit` and no `wait`, wait up to `min(limit, 300)` s. After a stopped route, the reply's first hints are the calls that apply: `do {save: true}` to keep the checked draft with the open connections listed, the `continue_id` call when untried connections remain, and the router's `open_by.next`. Undo is offered only when the edit made the design worse and kept nothing.

**Tests.** The same call returns `state: stopped` or `done` in one reply. A call with an explicit `wait` keeps it. A stopped route's hints contain no undo.

### 5. Search router strategies in the engine, not one response at a time

The router takes 30 arguments ([pcb_route_contract.rs](../../../../crates/engine/src/core/pcb_route_contract.rs)). On 13 December the route sessions tried presets, `plane_cost`, `shove`, `via_cost` and intent overrides one response at a time, with 9 route-then-undo pairs; routing took 54.5% of the route family's cache reads. `kelvin.tryCopper` and `kelvin.tryLabels` already run candidates on copies and keep the best ([try_copper.rs](../../../../crates/plugins/src/host/try_copper.rs), at most 8 candidates and 64 calls).

[route_ladder.py](route_ladder.py) measured what an engine-side ladder would find. It routed the stripped `pic_programmer` with `max_seconds: 240` and `retry: true` (176 s, 85 of 86, one `plane_split` on `Net-(R8-Pad1)`), then retried only that net under four option sets, undoing only attempts that changed the board ([ladder-ec1063a7.json](ladder-ec1063a7.json)):

| Options on the failed net | Routed | Seconds | Board errors after | Router's suggested next |
|---|---:|---:|---:|---|
| `shove: true` | 0 of 1 | 15.9 | 1, unchanged | the same with `retry: true` |
| `plane_cost: false` | 0 of 1 | 6.9 | 1, unchanged | the same with `retry: true` |
| `shove: true, plane_cost: false` | 1 of 1 | 11.1 | 0 | none, the board is complete |
| `preset: "thorough"` | 0 of 1 | 15.6 | 1, unchanged | the same with `retry: true` |

One combination completes the board with no DRC error. All four attempts together took 49.5 s. The router's suggestion after each failed attempt repeats that attempt's options with `retry: true` and never proposes the combination. A model following those suggestions spends a response per attempt and still may not find it. Trading plane gaps for completion is a design choice, so the reply must name it.

The timing matters too. With the same `max_seconds: 120` and `retry: true`, the main suite's route stopped at 83 of 86 with three plane splits, and my first ladder run stopped with seven connections open on the time budget. Failures differ from run to run, as the `max_seconds` description warns. A ladder inside one call sees the same board for every attempt; a model's attempts spread over minutes do not.

**Proposed.** After a run with failures, `board.autoroute` (or a `kelvin.tryRoute` in the `tryCopper` mould) retries only the failed connections under a fixed ladder, each on a copy, and keeps the first that connects more and adds no error. It returns one table: options, routed, vias, length, new violations, plane gaps crossed, existing items shoved, seconds. When nothing on the ladder helps, the reply says so and names the blocking pour, so the model stops searching.

**Tests.** On the stripped `pic_programmer` at 85 of 86, one call reports the four rows above and keeps the third. With a ladder in which no row helps, the board is unchanged and the reply names `Net-(R8-Pad1)` and the GND pour. Copper that `keep_nets` protects is never shoved.

### 6. Let a persisted save carry its export

`do {save: true, code: kelvin.setup({title_block: {revision: 'D'}}), plan: [job.run pcb export step]}` is refused: "do takes one of code, plan, setup, plugin or undo; got code and plan." The export needs a second call. Its reply is 1,906 B and names the scratch folder's absolute path six times. In the pilot, delivery took 5 responses and 672,239 cache reads.

**Proposed.** Accept `plan` after `code` or `setup`. Run the code, pass the save gate, then run the plan steps only when `persisted: true`. A held save reports `plan: skipped, save held` and writes no file. Paths in the reply are relative to the project. Neon proposes the same ordering for `do {save, plan}`.

**Tests.** One call saves and writes `out/board.step`. With a new error in the edit, the STEP file does not exist and the reply says the plan was skipped.

### 7. Show every setting a command clears

`kelvin.apply('board.set_title_block', {revision: 'E'})` clears the title "SERIAL PIC PROGRAMMER" and the other fields, as documented ("absent sets empty"). The reply says only `changes: modified: settings: 1`. On the first build, `kelvin.changes()` showed `title SERIAL PIC PROGRAMMER -> none`. The agent cannot see the loss, and the next save writes it. `kelvin.setup({title_block})` merges correctly and search ranks it first; the 13 December transcripts never called `board.set_title_block`. The command matches KiCad's API, so keep its meaning and change the reply.

**Proposed.** Edit replies list changed setting fields with before and after values, as `kelvin.changes()` already does.

**Test.** The reply to the call above contains `title: "SERIAL PIC PROGRAMMER" -> ""`.

### 8. Say when a call changed nothing

After the lamp build and route, a second `board.autoroute` routes nothing (`routed: 0`). Its reply has no `changes` block and no undo note, and it adds no undo step. The `do {undo: "undo"}` a model sends to take back its retry removes 113 items: the whole build and route. `job.run` replies already warn that undo "may take back an earlier change"; `do` replies with code do not. My second ladder run made this mistake: the undo after a no-change attempt took back the 85-connection route, and the next three attempts ran on a board with no tracks.

**Proposed.** A `do` that changed nothing says `changes: none` and names what undo would take back instead, for example `undo: "would take back the previous step, Agent script (113 items)"`.

**Test.** The retry reply above contains `changes: none` and the description of the step that undo would remove.

### 9. Make the first Git commit work

At `--level all`, `plan: [vcs.init, vcs.commit {message: "baseline"}]` fails with "Nothing to commit: no staged change", although the commit's description says it stages the files. `vcs.status`, a read, reports `files: may_have_changed` and lists all 14 project files under `files_written` with 0 bytes. With `paths` and no Git identity in the environment, the commit fails with Git's "Failed to create author signature: the name and the email must not be empty"; on the second build it worked with `author_name` and `author_email`. `vcs.diff` returns a raw S-expression patch; the semantic `kelvin ax diff` exists only in the shell.

**Proposed.** A commit without `paths` after `init` stages the project's design files. The identity error names `author_name` and `author_email`. Read steps report no writes.

**Test.** `vcs.init` and `vcs.commit {message}` return a head commit in one call; `vcs.status` reports no `files_written`.

### 10. Give lookups candidates and near names

`kelvin.lib.resolve(["Switch:SW_Push"])` returns `status: needs_footprint` and no candidates, because the symbol has no footprint filters. On the first build, a build dry run with a wrong footprint said "check the footprint with kelvin.lib.footprint" without near names. `kelvin.lib.create` names the footprint after its package (`kelvin-parts:SOIC-8_3.9x4.9mm_P1.27mm`), so `render {view: "footprint", of: "kelvin-parts:OPA_SO8"}` fails with "kelvin.lib.find lists the footprints". `lib.create` still attaches a picture without `picture: true`, although the startup text says to pass it; the picture shrank from 1536x636 on the first build to 856x376.

**Proposed.** `resolve` ranks footprints by pin count and keywords when filters are empty. A not-found error lists the three nearest names. `render` and the library calls accept a symbol id and use its linked footprint.

### 11. State the session level before the model tries a gated call

`kelvin.sim.run` at the default level fails with `needs level all`. The gate is deliberate: [policy_tests.rs](../../../../crates/plugins/src/policy_tests.rs) requires level `all` for anything that starts the simulator because "SPICE text can run programs". The shell's `kelvin sch sim` runs the same analysis, and the user's shell permission is its consent point. The startup text names neither the level nor the gated families, so the model learns the boundary by failing. `kelvin sch sim` also rejects `--brief`, which `kelvin sim netlist` has, and on the first build it needed a `(gain)` suffix on AC signals.

**Proposed.** Say the level and what needs `all` in one startup sentence. Make the refusal name both routes: restart with `--level all`, or run `kelvin sch sim … --brief` in a shell the user allows. Give `sch sim` the `--brief` measurement output of `sim netlist`. Keep the gate.

### Smaller items

- The `do` reply already verifies; 205 design scripts still ran a full `kelvin.drc()`. A `drc` call inside a script that edits could return the verify result for the same revision.
- `kelvin plugin scaffold` copies 761,714 B of type files into every plugin folder, 687,320 B of it `kelvin-operations.d.ts` (first build).
- A setup net class named "Power" fails against an existing "POWER" without naming it, and the error includes `__kelvinSetupBrief(JSON.parse(...))`, 1,248 B (first build).
- `project.archive` without `project` fails with "argument is required"; search maps "project save as" to `project.create` (first build).
- Legacy MCP needs `open`, `execute` and `save` for one saved edit; `--full-tools` has no `do` ("unknown tool: do"). Both catalogues are unchanged on `ec1063a7`: 10 tools, and 686 over 22 pages with 51,298 B on the first.
- On a Mac with no global library tables, a binary outside KiCad.app finds no libraries until `KICAD_STOCK_DATA_HOME` is set (first build).

### Controls that pass

- Review: one `kelvin.inspect({refill: true})` on the injected `video` board finds the narrow track, the small drill, the close track and the missing decoupling capacitor. The 13 December review session took 21 responses, tiled seven schematic renders at 1000 px, ran DRC five times, built its own connectivity graph and read Gerbers in Bash. The startup text now gives `kelvin.inspect({refill: true})` for review.
- Setup: one `do {path, setup: {board_stackup, net_classes, title_block}, save: true}` persists with `approval: exact_setup` (first build).
- Power symbols: `kelvin.build` with `rails` places 16 power symbols with 0 ERC errors in one call. This targets the pilot's largest group, 12 responses on power symbols.

## The rule behind these fixes

Every fix above follows from four rules, and they apply to tasks nobody has traced:

1. A hold names the exact call that clears it. When the content of that call is already known, the call rides with the edit.
2. Deterministic follow-up work runs inside the call and is reported: refill the zones the edit touched, tidy the silk of parts the call placed, wait until the caller's limit, try the router's fallbacks on copies, export after a persisted save.
3. Replies say what changed and what undo would take back. Hints follow the hold: they point at the blocker, not at the first warning, and offer undo only when the edit kept nothing worth keeping.
4. A capability has one policy, and the startup text states it.

Rules 1 and 3 can be enforced by one test: for each hold kind, run the reply's first `next` call verbatim, and require that it clears the hold or returns a narrower one. On `ec1063a7` no hold passes. `rules_changed` gives prose, not a call. The stale-fill `new_error` suggests a render. `route_stopped` suggests a render and undo, while the router's own next call sits unused under `open_by`. The checks in `findings.py` produce each of these replies and can seed the test.

None of this hides a failure. Every automatic step is reported in the reply and sits in the same undo step, and every hold that exists today still holds when its condition is real.

## Entry points by workflow family

[families.py](families.py) reads the live catalogues and maps each entry point to a family ([families.json](families.json)). The tool catalogues were read on the first build and are unchanged on `ec1063a7`. Script methods come from an inventory of 18:55 with 72 methods; `kelvin.tryLabels` and `kelvin.board.pour` arrived after it.

| Family | `--full-tools` | Script | CLI | IPC | Legacy | Checked here |
|---|---:|---:|---:|---:|---:|---|
| board layout edit | 159 | 33 | 0 | 17 | 0 | stale fill, silk, labels, title block |
| library | 142 | 12 | 5 | 0 | 0 | resolve, create, render |
| schematic edit | 127 | 0 | 1 | 1 | 0 | build with rails |
| routing and repair | 58 | 3 | 2 | 1 | 0 | wait, stopped route, ladder |
| project lifecycle | 44 | 0 | 13 | 10 | 3 | open, archive, switch with unsaved edits |
| setup and rules | 40 | 2 | 1 | 16 | 0 | setup save, rule approval |
| review and checks | 33 | 10 | 12 | 20 | 2 | inspect with injected faults |
| git | 32 | 0 | 3 | 0 | 0 | init, commit, status |
| fabrication | 27 | 10 | 51 | 1 | 0 | deliver, fab check, STEP export |
| simulation | 15 | 1 | 2 | 0 | 0 | level gate, `sch sim` |
| plugins and scripting | 9 | 1 | 14 | 14 | 5 | scaffold, plugin test |

The default MCP reaches every family through four tools: `open`, `do`, `render` and `search`. Its startup cost on `ec1063a7` is 869 B of instructions and 3,785 B of tools ([startup-ec1063a7.json](startup-ec1063a7.json)). Python `pcbnew`, the IPC server and the attached app were read from source only.

## Agreement with the other audits

Neon's journey audit reports neighbours of three findings here. Its N-04 is the setup case of the rule hold: rule changes made in code need a second call, and its fix routes setup through `do {setup}`. Finding 1 is the case that fix does not reach, rule changes a build declared before the edit that saves them. Its N-09 covers the tidy defaults behind finding 3, and it notes that `kelvin.drc()` skips the refill that finding 2 adds to the save gate. Both audits report the delivery subfolder (now fixed), level labels in search, the `lib.create` picture, the size of the type files, library table diagnostics, the legacy and full catalogues, and an ordered save before `job.run` (finding 6). Findings 4, 5, 7, 8, 9 and 10 are not in Neon's report. Neon covers search recall, coordinate units, schematic `look`, plugin runs, and Python and attached parity, which I did not retest. I disagree with the handoff's "keep rule approvals bound to the reviewed revision", for the reason in finding 1.

## What ran, on which build

The binary at `~/kelvin-build/target-tokens16/debug/kelvin` was rebuilt four times during this audit. I pinned copies and recorded which runs used which:

| Build | SHA-256 | Built | Runs |
|---|---|---|---|
| first | `174feafa…` | 20:46:44 | exploratory probes, the design journey, families, the smaller items marked "first build" |
| second | `1e535dab…` | 21:23:20 | Git identity, rule array with code |
| `d32ac243` | `d32ac2436d792c83…` | 21:27:07 | full suite ([observed-d32ac243.json](observed-d32ac243.json)) |
| `3af9d979` | `3af9d9791efdbc9b…` | 21:39:10 | full suite ([observed-3af9d979.json](observed-3af9d979.json)) |
| `ec1063a7` | `ec1063a7774f7dc2…` | 21:34:04 | full suite, undo check, startup sizes, router ladder ([observed-ec1063a7.json](observed-ec1063a7.json), [ladder-ec1063a7.json](ladder-ec1063a7.json)) |

- Every run set `KELVIN_OFFLINE=1` and its own `HOME`, `KELVIN_CONFIG_HOME`, `KICAD_CONFIG_HOME`, `KICAD_CACHE_HOME` and temporary folder in the session scratchpad. Demo projects were copied from `~/kelvin-ref/kicad/demos` and made writable. Stock libraries were read from the KiCad 10.0.7 bundle in `/Applications/KiCad`.
- The calls were made by scripts, not by a model. A model may take a different path; the transcripts show what models did with the same replies on earlier builds.
- Not run: the GUI and attached app, the IPC server, Python `pcbnew` (`kipy` and `pynng` are not installed), Windows, the network and any paid model session. The 16 December transcripts are on the PC.
- Another session edited `try_copper.rs`, `do_tool.rs`, `feedback.rs`, `surface.rs`, `text.rs`, `parts.rs`, `prelude.js`, `fab_check.rs`, `delivery.rs` and others while I worked. Claims without a build name were observed on `ec1063a7`; the others name their build.

## Rerun

```sh
cd docs/audit/2026-12-16/opus-journeys
JOURNEY_DEMOS=~/kelvin-ref/kicad/demos python3 -I -B findings.py ~/kelvin-build/target-tokens16/debug/kelvin /tmp/journeys
JOURNEY_DEMOS=~/kelvin-ref/kicad/demos python3 -I -B route_ladder.py ~/kelvin-build/target-tokens16/debug/kelvin /tmp/ladder
python3 -I -B ledger.py /tmp/ledger $(find ~/kelvin-build/release-exec/studio/trace-review/raw -name transcript.jsonl)
python3 -I -B patterns.py /tmp/ledger/ledger.json > /tmp/patterns.json
```

`findings.py` takes check names to run a subset. `JOURNEY_STOCK` overrides the stock library folder. The other scripts are [harness.py](harness.py) (isolated environment, MCP client), [strip.py](strip.py) (removes all copper tracks from a demo), [inject.py](inject.py) (the four review faults of `xtask/src/bench_agent/review.rs`), [ledger.py](ledger.py) (per-call ledger from transcripts), [journeys.py](journeys.py) (the first scripted design journey) and [families.py](families.py).
