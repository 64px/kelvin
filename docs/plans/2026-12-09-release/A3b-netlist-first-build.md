# A3b Netlist first: `kelvin.build` makes a connected schematic and a first board from parts and nets

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: a new composite verb whose shape every design job will use; a wrong shape here is expensive. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,400 changed lines (about 600 JavaScript and Rust glue, 150 docs and d.ts, 650 tests and fixtures). If the board placement of step 6 pushes the total past 1,500, stop after step 5 and hand the state back: step 6 becomes package A3b2 |
| Depends on | A3a (a project to build into), A3c steps 1 to 3 (the library card and `lib.pick`, which `build` calls), A2a (the `do` structure and the `Do` hint syntax) |
| Blocks | A5 |
| Owns | `crates/plugins/src/build.js` (new, included from `prelude.js`), `crates/plugins/src/prelude.js` (one `include` line and one export), `crates/plugins/kelvin.d.ts` (the `build` block), `crates/plugins/src/tests_build.rs` (new) |
| Shares | `crates/plugins/src/prelude.js` and `kelvin.d.ts` with A2b, A3a, A3c, A3d (each adds a separate block; order A2b, A3a, A3c, A3b, A3d); the `lib` calls with A3c (A3c first) |

## Outcome

- A design job from a text spec drops from dozens of `symbol.place`, `label.add`, `search` calls to two or three: `kelvin.build({parts, nets})` places every symbol, connects every pin by net name, sets footprints from the library, updates the board from the schematic and gives it a first placement; the reply says what was left over.
- Evidence to reproduce: j1 of the audit used 13 calls (16 to 28) and about 9 KB of agent-written JavaScript (calls 19, 21, 22 are 2,965, 2,882 and 1,799 bytes of code) for the schematic and board hand-over, plus 12 shell calls for pin names. The same design is one `build` call whose argument is the parts and the nets.
- The schematic is KiCad-clean for what `build` does: ERC reports no unconnected pin that the spec did not leave out on purpose, no `power_pin_not_driven` without a flag, and `kicad-cli sch export netlist` gives exactly the nets of the spec.
- A second call with the same spec changes nothing; a call that fails changes nothing.

## Findings covered

This package is the "netlist-first creation verb" and "schematic verbs" of `ax-research.md` section 3.4 (changes 2 and 7), and the consequence of AXT-02 and AXT-03 for creation.

| Id | Sev | One line | Anchor in the live tree (commit `fbc72a129`) |
| --- | --- | --- | --- |
| RES-02 | S1 | No creation verb above single commands: `symbol.place`, `label.add`, `board.update_from_schematic` exist, but the commands for a new design appear nowhere in the always-on text, so an agent searches each one | `crates/engine/src/core/sch_create.rs:40` `symbol.place`, `:132` `label.add`, `:174` `no_connect.add`, `crates/engine/src/core/sync/mod.rs:57` `board.update_from_schematic`, `sch_cvpcb.rs:38` `symbol.assign_footprints`; the always-on text `crates/ax/src/do_tool.rs:12-24` names only `field.set`, `schematic.annotate`, `wire.add`, `board.update_from_schematic` |
| RES-07 | S2 | Schematic work shows no advantage over KiCad in the benchmark (tasks 9 and 10: 1.00x and 0.92x of the KiCad arm's cost; task 10 took 8, 6 and 8 calls against 3) | `docs/ax/scoreboard.md` tasks table rows 9 and 10 (`ax-research.md` 3.4 change 7) |
| AXT-03 (creation half) | S2 | The agent asked `search` for each creation command by exact name to learn its arguments | j1 calls 1, 2, 16, 17, 56, 57, 67 |

## How the code works today

The agent in j1 did this by hand (the transcript is the specification of what to automate):
1. Place every symbol on a grid with `symbol.place {lib_id, at, reference, value, footprint}` (call 19: 27 symbols, one `apply` array).
2. For every pin of every symbol, `label.add {text: <net>, at: "REF:PIN"}`. `label.add`'s `at` is an anchor: `[x, y] in nanometres, or REF:PIN` (`sch_create.rs:143`), so no pin geometry is needed; `auto_rotate` turns a label away from the pin.
3. `no_connect.add` on pins that stay open.
4. Delete the power symbols and flags it had added (calls 23 to 27) after ERC complained.
5. Add a board outline with `board.add_polygon` (call 28), then `board.update_from_schematic` makes footprints with nets; `symbol.assign_footprints` fixes footprints from the library defaults.
6. Place each footprint with `board.set_footprint_properties {selection, x, y, angle, side}` (calls 31, 34, 39).

What stands in the way today: the agent does not know pin numbers (it read `.kicad_sym` files in a shell: AXT-02), has to learn four to six command signatures through `search`, and writes 2 to 3 KB of JavaScript per stage. Errors come back one command at a time (call 23: `item.delete` of a name that does not exist; call 41: `assign_footprints` with a map).

JavaScript side: `crates/plugins/src/prelude.js` is the source of `kelvin.*` (`const PRELUDE: &str = include_str!("prelude.js")`, `sandbox.rs:15`). Scripts run synchronously with `kelvin.apply(calls)`; a script that throws changes nothing. Limits: 5 s of script time, 120 s in all, 20,000 applied commands per run (`clock.rs:21`); host time (the engine) is not counted in the 5 s.

## Work, in order

1. **Read the spec and refuse early.** `kelvin.build(spec)` in `build.js`, `spec` JSON:
   ```js
   kelvin.build({
     parts: [
       { ref: "U1", symbol: "RF_Module:ESP32-C3-MINI-1" },            // footprint and value from the library
       { ref: "C1", pick: "cap 100nF 0603" },                         // A3c lib.pick: symbol, footprint, value
       { ref: "R1", pick: "res 10k 0603" },
       { ref: "J1", symbol: "Connector:USB_C_Receptacle_PowerOnly_6P", footprint: "Connector_USB:USB_C_Receptacle_GCT_USB4125-xx-x_6P_TopMnt_Horizontal" },
     ],
     nets: {
       "+3V3": ["U1.3", "C1.1", "R1.1"],        // "REF.PIN": number or the symbol's pin name
       "GND":  ["U1.1", "C1.2", "J1.A12"],
       "EN":   ["U1.EN", "R1.2"],
     },
     rails: ["+3V3", "GND"],      // optional; default: nets named GND, VCC, VDD, VBUS, +<digits>V<digits>, +5V, +3V3
     unused: "no_connect",         // or "leave" (default "no_connect")
     board: { place: "auto", size_mm: [30, 45], holes: 4 },   // optional; step 6
   })
   ```
   Validation, all before anything changes, each failure naming the part or net and the fix: every `ref` unique and not already used by a different symbol (G3: a ref that exists with the same symbol is skipped and listed under `kept`); every pin named in `nets` exists on its symbol (pin names resolved against the library card of A3c: a pin name that matches several pins is refused with the candidate numbers; the spec may use `U1.EN` or `U1.8`); a pin appears in at most one net; every net has two or more pins unless it is a rail. Return all the problems at once, not the first (checklist E1): `{error: "spec", problems: [{part|net, why, fix}...]}` (at most 20).
2. **Place symbols.** Grid placement, deterministic: order by ref prefix class (U first, then J, then R, C, others), cell pitch from the symbol's bounding box in the library card (`w`, `h` in mm) plus 15 mm margin for labels, rows of at most 6, origin at the sheet's top left inset by 30 mm, positions rounded to a multiple of 100 nm as `symbol.place` requires (`sch_create.rs:51`). One `kelvin.apply` array of `symbol.place {lib_id, at, reference, value, footprint, unit, annotate: false}`. Multi-unit symbols: place every unit (the card says how many) with `unit: n` below each other. A5-sized paper: set the sheet to A3 when more than 40 symbols (use the existing sheet command: `rg -n 'paper' crates/engine/src/core/sch_*.rs`).
3. **Connect by name.** For each net, for each pin, one `label.add {text: net, at: "REF:PIN", auto_rotate: true}` (local label). For nets in `rails`: `symbol.place` of `power:<NET>` (`power:GND`, `power:+3V3`, ...: the library has them; a rail with no power symbol in `power:` is a local label) with its pin end coincident with the symbol pin's end (KiCad connects coincident pin ends; no wire), one per net per sheet; then one `PWR_FLAG` (`power:PWR_FLAG`) on a rail that has no pin of electrical type `power_out` or `output` among its pins, so `power_pin_not_driven` does not fire. Pins listed in no net: with `unused: "no_connect"`, `no_connect.add` on each pin whose electrical type is not `power_in`; a `power_in` pin that is in no net is a spec error (step 1) unless listed in `ignore: ["U1.12"]`. All calls of steps 2 and 3 go into one `kelvin.apply([...])` so the whole schematic is one undo step; chunk by 2,000 calls only if the 20,000-command limit would be crossed.
   - Trap: do not use global labels for signals: they change the net name seen by KiCad (`/EN` becomes `EN`) and would differ between a one-sheet and a hierarchical design; local labels give `/EN`, which is what KiCad users expect for a single-sheet project. Power symbols give `GND`, `+3V3` as KiCad does.
   - Trap: the net names the board sees are `/EN`, `/SDA` (local label on the root sheet gets the `/` prefix); the agent's later `find {net:"EN"}` will not match; A2b step 11 makes `find` accept both spellings of slashes inside a name, not a missing leading slash; `build`'s reply therefore lists the board net names it produced (`nets: {"EN": "/EN"}`) for the first ten nets that differ.
4. **Footprints and the board.** If the spec has `board`, then: footprints come from the `symbol` or `pick` footprint field (set in step 2); `board.update_from_schematic {}` creates footprints with nets; check that no footprint is missing (`kelvin.find({kind:"part"}).matches == parts.length`) and list the ones without a footprint under `unresolved`. This is the step where the j1 agent needed `symbol.assign_footprints` and `board.exchange_footprints`; with the footprint set at placement neither is needed.
5. **Check and report.** Run `kelvin.erc()` once at the end (the `do` tool runs it anyway: do not run it twice; return the counts from the reply of `do` by leaving them to `verify`; inside `build` only count `unconnected pins` that were left on purpose). Return, in TOON-friendly shape, at most 1.5 KB for 30 parts:
   ```
   parts: 27   placed: 27   kept: 0   labels: 71   power_symbols: 6   no_connects: 9
   nets: 14    rails: [+3V3, GND]
   board: {footprints: 27, outline_mm: [100,100,130,145], placed: auto, outside_outline: []}
   unresolved: []
   board_net_names: {EN: /EN}
   next: ["render {view: \"schematic\"}", "do {code: \"return kelvin.drc.local({box: ...})\"}"]
   ```
   `dry_run: true` returns the same report and changes nothing (G1, using `kelvin.apply(..., {preview: true})`).
6. **A first board placement (`board.place: "auto"`).** Deterministic and simple; the goal is a legal start that the agent then refines, not good layout.
   - Outline: if the board has none and `board.size_mm` is given, `kelvin.board.setOutline({rect: [100, 100, 100+w, 100+h]})` (A3a). If neither, refuse with "give board.size_mm".
   - Mounting holes: `board.holes: n` places n footprints `MountingHole:MountingHole_2.2mm_M2` (A3c `lib.pick("hole M2")` returns it) at the inset corners (3.5 mm) as `board.place_footprint {footprint, at, reference: "H1"...}`.
   - Connectors (refs starting with `J`, `P`, `USB`): centred on the left edge, stacked with 3 mm gaps, pointing outwards (angle by the footprint's own `PCB Edge` hint when A3c's `lib.footprint` card reports one; else 0).
   - Passives with a pin on a net shared with an IC pin: `board.place_footprint {near: "<IC>.<pin>"}`-style placement through `board.set_footprint_properties` at the free spot of `near` (the engine's free-spot search is what `place_footprint {near}` uses, `INSTRUCTIONS` line 21); nearest IC pin first, ICs first.
   - Everything else: a row below the ICs at 2 mm spacing inside the outline.
   - Parts that do not fit are listed in `board.outside_outline` and left at the origin; the agent decides (bigger board or rearrange). Never silently overlap courtyards: after the placement run `kelvin.drc.local({box: outline})` once and report `courtyard_overlaps: n`.
   - What this does not do: no layout by function, no antenna keep-out, no routing. The agent has `item.move`, `render`, `board.autoroute`.
7. **d.ts and search.** Add the `kelvin.build` block to `kelvin.d.ts` with the spec type and one complete example (the six-part LED and button example of the test, not a benchmark task) so that `search "build design from parts and nets"` returns it first (A3c's recipe table lists it under "to make a new design"). Examples in the doc must not be copied from tasks of `xtask/src/bench_ax` (A1a).

## Proof

- Reproduction of the pain: replay of j1 (`~/kelvin-build/audit/ax-runs/j1`, `analyze.py j1 --calls`, calls 16 to 28 and 34 to 42) is the baseline: 13 calls and about 9 KB of JavaScript plus 12 shell calls. After: the same parts and nets as one `kelvin.build` argument, written by the executor by hand from the j1 final board (`j1/work/sensor-node/sensor-node.kicad_sch`: read the nets with `kicad-cli sch export netlist`), runs in one `do`. Paste the `build` argument size and the reply into the PR.
- Independent oracle (not Kelvin): for the fixture spec, `kicad-cli sch export netlist --format kicadxml` of the saved schematic equals the spec's nets as a set of sets of `REF.PIN` (power symbols and flags excluded, local labels `/NET` and power nets `NET` compared by stripping the `/`). Test: `build_gives_exactly_the_nets_of_the_spec_as_kicad_reads_them` (needs `kicad-cli`; `#[ignore]` without `KICAD_CLI`, run in the lane gate). Break: drop the label of the last pin.
- Other tests under the bar of AGENTS.md "Verification", each broken once before commit: `build_twice_changes_nothing` (guards idempotence; break: ignore existing refs), `a_spec_with_an_unknown_pin_name_lists_every_problem_at_once` (logic no gate reaches; break: stop at the first), `a_failing_build_changes_nothing` (guards the user's files and the rewind; break: apply the symbols before validating), `a_rail_without_a_driver_gets_one_power_flag` (pins the j1 ERC fault of calls 23 to 27; break: omit the flag), `the_first_placement_puts_decoupling_near_its_pin` (property: every capacitor whose nets are `{rail, GND}` and which shares a rail with an IC pin ends within 6 mm of that pin; break: place on a grid).
- ERC: a built fixture has `kicad-cli sch erc` errors 0 (warnings may list library ones; record them).
- Cost: report the `do` reply bytes of the build call and the number of agent calls to reach a saved, ERC-clean schematic in the A1a `design` family (seed fixed) before and after, on the A1b `kelvin` arm.

## Out of scope

- Library queries and `lib.pick`: A3c. Project creation and outlines: A3a. Reading schematics: A3c.
- Hierarchical sheets, buses, differential pairs in the spec; placement by function; routing quality: later packages.
- The always-on text that mentions `build`: A5.
- Deleting or changing any existing command.

## Owner decisions

1. Where the verb lives: JavaScript composition (this plan) or a Rust engine command `design.build` (callable from `do {plan}`, the CLI and the app). Recommendation: JavaScript now, because it uses only tested public calls and ships in days; promote to a Rust command only if the A1a `design` family shows the JavaScript limits (5 s of script time per call chain) binding. Default: JavaScript.

## Dropped

None.
