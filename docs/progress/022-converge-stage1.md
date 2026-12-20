# 022-converge-stage1: live layout intent ops (Kelvin 0.2.2)

Branch `022-converge-stage1`, seat `seat-eng`. Evidence: `~/kelvin-build/022/converge-stage1/`.
Spec: section 4 of `docs/plans/2026-12-20-0.2.2.md` (kept outside the repo), ranks 1 and 2 of `docs/plans/2026-12-18-attach-agent-efficiency.md`, baseline `docs/ax/attach-baseline.md`.

## Design (decided, not asked)

| Piece | Where | How |
| --- | --- | --- |
| Placement legalization (deterministic Rust) | `crates/engine/src/core/pcb_layout.rs`, `pcb_converge.rs` | Commands `board.place_group`, `board.decouple`, `board.open_channel`. They reuse the nearest-free-spot search of `board.place_footprint near` (`pcb_place_near::spot`): courtyards, pads against other nets, board outline. Moves are `commit.modify`, so one command is one undo step and an error rolls the whole command back. |
| Orchestration | `crates/plugins/src/layout.js` (lazy module, same pattern as `build.js`) | `kelvin.layout.place_group/decouple/read`, `kelvin.board.reroute`, `kelvin.converge`. Each call runs inside `kelvin.attempt` and compares the DRC rule counts before and after (`copperState`); more errors of any rule, or more opens where the op may not add them, rewinds the draft and the reply says `applied:false`. A script run is one draft, so the whole `do` is one undo step. |
| `kelvin.board.pour` | `prelude.js` (`pour`, `relievePour`, new `solidPads`) | It already upserted (reuses zones, adds missing layers). New: `mode:"upsert"` accepted, `thermal:"auto"|"relief"|"solid"|"none"`. `auto` turns `bridge` on and, when smaller reliefs and bridges do not clear a starved pad, sets only those pads to a solid zone connection (`board.set_pad_properties zone_connection:"solid"`), DRC checked. |
| `do {dsl}` | `crates/ax/src/do_tool/dsl.rs` | New verbs `decouple`, `reroute`, `converge`, `read`; `place` takes several refs with `edge=`, `near=REF[.N|.S|.E|.W]`, `gap=`, `align=`, `turn=`; `pour thermal=`. Still compiled to JS. |
| Board reading | `kelvin.layout.read()`; `open {format:"dsl"}` (`crates/cli/src/surface.rs`); dsl verb `read` | One text block in the notation the dsl writes. |

Why the loop is JS and not Rust: `kelvin.build`'s pour repair (`relievePour`, `copperState`) already lives in the prelude and the host op for DRC; a Rust loop would duplicate it. The geometry that must be deterministic (slots, spots, nudges) is Rust.

Decisions for the owner to know:
- `unroute` default on: `place_group`/`decouple` remove the routed copper of the parts they move (`board.unroute_selected`), then DRC is compared. Opens may rise there, new DRC errors may not.
- When the DRC cannot be read completely (capped, not checked) the change is kept and the reply says `unchecked`.
- No new deviation from KiCad 10 files: all outputs are ordinary footprint moves, tracks, vias and zone settings.

## Status

See the table at the end for each proof-bar number; filled in as runs land.

## Done

- Engine commands, JS module, prelude wiring, d.ts docs, DSL verbs, `open {format:"dsl"}` (code written; see Evidence for what ran).

## Remaining / not proven

- Everything below "Evidence" that is empty.

## Evidence

(empty until a run lands)
