# 022-converge-stage1: live layout intent ops (Kelvin 0.2.2)

Branch `022-converge-stage1`, seat `seat-eng`. Evidence: `~/kelvin-build/022/converge-stage1/`.
Spec: section 4 of `docs/plans/2026-12-20-0.2.2.md` (kept outside the repo), ranks 1 and 2 of `docs/plans/2026-12-18-attach-agent-efficiency.md`, baseline `docs/ax/attach-baseline.md`.

## Design (decided, not asked)

| Piece | Where | How |
| --- | --- | --- |
| Placement legalization (deterministic Rust) | `crates/engine/src/core/pcb_place_near/layout.rs`, `converge.rs` | Commands `board.place_group`, `board.decouple`, `board.open_channel`. They reuse the nearest-free-spot search of `board.place_footprint near` (`pcb_place_near::spot`): courtyards, pads against other nets, board outline. Moves are `commit.modify`, so one command is one undo step and an error rolls the whole command back. The files sit under `pcb_place_near/` because `core/mod.rs` is at exactly 1000 lines and a new `mod` line there fails the file-size gate. |
| Orchestration | `crates/plugins/src/layout.js` (lazy module, same pattern as `build.js`) | `kelvin.layout.place_group/decouple/read`, `kelvin.board.reroute`, `kelvin.converge`. Each call runs inside `kelvin.attempt` and compares the DRC rule counts before and after (`copperState`); more errors of any rule, or more opens where the op may not add them, rewinds the draft and the reply says `applied:false` with `new_errors` or `opens_added`. A script run is one draft, so the whole `do` is one undo step. |
| Router and pours | `layout.js` `suspended()`, `solidify()` | The router refuses to finish when a pour is present, because it refills the zones itself and then honors `plane_split` and `starved_thermal` (measured on the motor board: 5 of 11 connections failed; `zone.unfill` does not help, the router fills again). `reroute` and `converge` therefore take every net pour out for the route and put it back with `item.add` from the text that `kelvin.query("item")` gave, so the zone comes back as the same item (uuid, name, priority, locked, clearance, min width, thermal gap, spoke width, pad connection, fill mode, islands, hatch, layers, net, outline), then fill. Keepout and teardrop zones stay. The thermal repair of these two calls sets only the starved pads to a solid connection (`board.set_pad_properties zone_connection:"solid"`); it never edits the zone. `pour thermal:"auto"` (the user's own pour call) keeps its zone-level tuning. |
| `kelvin.board.pour` | `prelude.js` (`pour`, `relievePour`, new `solidPads`) | It already upserted (reuses zones, adds missing layers). New: `mode:"upsert"` accepted, `thermal:"auto"|"relief"|"solid"|"none"`. `auto` turns `bridge` on and, when smaller reliefs and bridges do not clear a starved pad, sets only those pads to a solid zone connection (`board.set_pad_properties zone_connection:"solid"`), DRC checked. |
| `do {dsl}` | `crates/ax/src/do_tool/dsl.rs` | New verbs `decouple`, `reroute`, `converge`, `read`; `place` takes several refs with `edge=`, `near=REF[.N|.S|.E|.W]`, `gap=`, `align=`, `turn=`; `pour thermal=`. Still compiled to JS. |
| Board reading | `kelvin.layout.read()`; `open {format:"dsl"}` (`crates/cli/src/surface.rs`); dsl verb `read` | One text block in the notation the dsl writes: `board WxHmm NL (layers) opens=N`, `parts: REF(pkg)@x,yrANGLE[B][*]`, `classes: Name(w=,clr=:nets)`, `zones: NET[layers]`. |
| Net names | `layout.js` `expand()` | `nets`, `class.nets` take short names and globs (`VM`, `OUT*`); each is matched against the board's nets by full name or last path segment (`/VM`), and an unmatched word is refused with a list of real nets. |

Why the loop is JS and not Rust: `kelvin.build`'s pour repair (`relievePour`, `copperState`) already lives in the prelude and the host op for DRC; a Rust loop would duplicate it. The geometry that must be deterministic (slots, spots, nudges) is Rust.

Decisions for the owner to know:
- The plan names `crates/engine/src/core/pcb_converge.rs`; the file is `core/pcb_place_near/converge.rs` for the 1000-line gate of `core/mod.rs`.
- `unroute` default on: `place_group`/`decouple` remove the routed copper of the parts they move (`board.unroute_selected`), then DRC is compared. Opens may rise there, new DRC errors may not.
- When the DRC cannot be read completely (capped, not checked) the change is kept and the reply says `unchecked`.
- `reroute` rolls back whole when the rebuilt pour leaves a starved thermal or an open it cannot repair (seen on the 40x30 test board: a `+5V` reroute isolates the through-hole GND pin J1.4). The reply names the rule. `converge` cannot fix that case: it starts only from open nets or errors that exist.
- The ERC `power_pin_not_driven` of the motor board is a schematic repair. It stays a second call (`symbol.add_power_flag` at the spot the ERC names), as in the benchmark (C11 and C12).
- `read` has no `drc=` count (the plan sketch has one): a DRC run per read is not free, and every `do` reply already carries the verify block.
- No new deviation from KiCad 10 files: all outputs are ordinary footprint moves, tracks, vias and zone settings.
- Agent text: the instructions line names `decouple`, `thermal=auto`, `converge` and `open {format:"dsl"}`; `reroute NETS|class:NAME` is left out for bytes (it is in the dsl usage errors and in `kelvin.d.ts`). After merging main with `022-agent-context`, the grid look and `022-patch-and-lock`: pin `4d7f98b2...`, tools/list 3,447 B (ceiling 3,450), instructions 1,238 B, always-on 4,685 B (ceiling 4,700). The merge made it 5 B too long; four `do` phrases were tightened (parity, deliver, verify, the Gerber check) and `place J1 edge=W` left the example line.

## Proof bar: the 04-design layout phase, scripted replay

Source: `~/kelvin-build/paired-isolated-1217/r5/runs/04-kelvin` (DRV8871 motor driver, 50x40 mm, 2 layers). The live run built the board in C06 (`kelvin.build` with a two-layer GND pour), then spent C07 to C20 (14 tool calls: 5 `search`, 9 `do`) widening `/VM`, `/OUT1`, `/OUT2`, redoing the pour on both layers, fixing two starved thermals (R3.2, U1.7) and adding a power flag.

Replay: `crates/cli/src/replay/motor.rs` (`cargo test -p kelvin-cli motor`). It runs the C06 script verbatim, then the layout phase through the same `do` tool the agent has:

```
do {dsl: "class Power w=0.5 clr=0.2 nets=/VM,/OUT1,/OUT2
reroute all
pour GND layers=F.Cu,B.Cu thermal=auto
converge
check"}
do {code: <power flag at the spot the ERC names>}
```

Result on seat-eng (debug build): layout phase = 2 calls instead of 14 (1 dsl call, 1 power flag call); the dsl call is one undo step; afterwards `drc=0 erc=0 opens=0 power_widths=0.5 pours=GND@F.Cu,GND@B.Cu`. Engine time of the dsl call 8.1 s (21 connections routed, 6.5 s of it the router). Not run: a live model run of the harness (needs a model session and the attach suite; the scripted replay stands in for it, so the turn count is the count of calls a model needs when it writes this script, not a measured model run).

## Tests and their break-checks

Each test was seen failing with one changed line in the code under test, then the line was restored.

| Test | Break that made it fail |
| --- | --- |
| engine `each_decoupling_capacitor_takes_its_own_power_pin_not_the_ground_pin_and_clears_the_part` | `pin_for` ignores taken pins; separately `is_ground` never true |
| engine `a_decoupling_capacitor_without_a_net_of_the_part_is_refused_and_nothing_moves` | no-shared-net error replaced by `unwrap_or(0)` |
| engine `a_group_goes_in_a_row_along_the_edge_ordered_by_where_its_nets_lead` | `row_order` keeps the given order |
| engine `a_group_beside_an_anchor_keeps_clear_of_the_anchor_and_a_locked_part_is_refused` | locked check removed from `place_group` |
| engine `a_part_in_the_channel_is_nudged_out_but_connectors_and_locked_parts_stay` | connector prefixes no longer pinned |
| plugins `decoupling_capacitors_scattered_...` | `decouple` passes only the first cap |
| plugins `a_pour_with_settings_of_its_own_comes_back_from_reroute_and_converge_as_the_same_zone` | a restored zone text altered (`thermal_gap`); the zone text, minus its fill, is equal before and after reroute and after converge |
| plugins `a_reroute_that_opens_a_connection_or_adds_a_drc_error_is_rolled_back_whole` | opens guard off (alone); new-error filter off (alone) |
| plugins `rerouting_a_class_widens_it_...` | class setup skipped |
| plugins `converge_routes_an_open_board_...` | keep rule inverted |
| plugins `a_converge_with_no_iterations_...` | `max_iters` ignored |
| plugins `a_pour_takes_thermal_and_mode_words_...` | `hot` accepted; `mode` check off; both-given check off; `solid` mapped to relief (four runs) |
| plugins `reading_the_board_gives_the_lines_the_dsl_writes` | `opens=` renamed |
| ax `an_error_names_the_line_and_the_form_to_use`, `the_layout_verbs_compile_to_the_calls_that_hold_their_words` | `hot` accepted for `thermal=`; `max_dist_mm` renamed |
| cli `the_fourteen_layout_calls_of_the_motor_driver_run_are_a_dsl_call_and_a_power_flag_with_no_error_left` | pours not rebuilt around the router: the reroute is rolled back, widths stay 0.2 |

## Gate runs (seat-eng, debug)

- `cargo te pcb_place_near`: 14 passed (5 new). `cargo te core::`: 1305 passed, 0 failed. `cargo te ax::` after the discovery rows: the two failing discovery tests pass (`ax::reference` rerun).
- Whole crates after the last code edit: `cargo test -p kelvin-plugins` 447 passed, 1 ignored; `cargo test -p kelvin-ax` 292 passed, 1 ignored; `cargo test -p kelvin-cli` 142 passed, 7 ignored (plus the integration test files, all passed).
- A word in the `reroute` doc ("some nets") made the nonsense control `play some jazz` match; the doc says "chosen nets" now. Another doc that uses a common word can trip that control again.
- `cargo xtask comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `agent-text`, `file-size`: 0 problems each. `cargo check --workspace --all-targets`: finished, no errors.
- Mac: `python3 ~/kelvin-build/021-size-check.py`: 0 over.

## Not proven

- A live model run of the benchmark (see above).
- `via_fanout` of `kelvin.layout.decouple` has no test of its own.
- The DRC `unchecked` branch (DRC capped or incomplete) has no test.
- `place_group` rollback on a new DRC error has no test: the Rust legalizer already refuses spots that `spot` finds illegal, and no fixture was found where a legal spot adds a DRC error. The guard is shared with `reroute`, whose two rollback scenarios are tested.
- No UI work, so no snapshots judged.
