# 022-focus-lenses

Branch `022-focus-lenses`. Four one-click Focus Lenses on the board canvas, reusing the net emphasis and item dimming of `Pcb::emphasize`. A lens is session state (`State.lens`, a Tab field): it never touches `Appearance` (layer visibility), the project files or the saved board.

## Design

- Engine sets (`crates/engine/src/core/focus_lens.rs`): `power_rails` (nets the review `Rails` call power, ground excluded, plus the capacitors of `decoupling_pairs`) and `high_speed_pairs` (nets whose name has a diff-pair polarity suffix with its mate present, nets that a custom DRC rule gives a pair, length or skew constraint, nets of a netclass with a tuning/impedance profile).
- App (`crates/app/src/shell/lens.rs`): `Lens` enum, `State::set_lens` (same lens again toggles it off), `clear_lens`, `poll_lens` (recomputes on engine stamp change, Unrouted follows the ratsnest edges every frame, Missing 3D models runs on a thread).
  - Unrouted nets: nets with an open ratsnest edge (all their pads, tracks, vias, zones light).
  - Missing 3D models: footprints with a shown model whose file is not found, or whose model resolves to a procedural stand-in (`synth::unresolved`).
- Emphasis: `State::board_emphasis` adds the lens nets (kept) and footprints (highlighted) to the existing sets; `Pcb::emphasize` dims the rest. An empty lens set dims nothing and the chip says "none found".
- Entry points: View > Focus Lenses (board), Cmd+K ("Focus power rails", ...), actions `Action::Focus(Lens)` in the keymap (rows `kelvin.Focus.*`, scope Board, no default key).
- Chip: the mode chip row shows `Focus: <lens>` with "Esc clears"; clicking the chip clears. Esc order: tools, selection, group, lens, net highlight.

## Decisions

- Ground is not a power rail for this lens (it touches every part and would light the whole board).
- No new deviation from KiCad: Kelvin-only view feature, no file token.
- Line limits: keymap.rs, mod.rs, tools/mod.rs, menubar.rs, core/mod.rs sit at their limits; edits are net zero or negative (Binding moved to `keymap/binding.rs`, `esc_clears_net_highlight` moved to mode_chip.rs as a State method).

## Status

See the bottom of this file for gate numbers and snapshots.
