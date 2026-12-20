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


## Done (2026-12-20)

- Engine: `core::focus_lens` (2 tests). App: `shell::lens_tests` (8 tests). Every test seen failing under a one-line break, code restored.
- Regression: 353 app tests in `shell::palette shell::keymap shell::mode_chip shell::menu_reach shell::tools shell::net_highlight shell::kicad shell::select shell::view_ shell::layer` and 38 engine tests in `core::pcb_route_intent core::focus_lens` pass.
- Gates on seat-app3: `cargo check --workspace --all-targets` clean, `comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `theme-check` all 0 problems, size-check 0 over.
- Measured set sizes (debug build): StickHub high-speed = the 16 USB nets (/D+, /D-, /U1D..U7D +/-), power = +5V, +3.3V, +1V8, VIN and 11 capacitors; pic_programmer power = VCC, /pic_sockets/VCC_PIC and C1, C6; unrouted and missing-3D sets are empty on both demos (fully routed, every model resolves), the chip then says "none found" and nothing dims. Compute time per lens 4 to 125 ms (first run on pic_programmer 125 ms, rest under 10 ms), Missing 3D models runs on a thread (133 ms here).
- Snapshots in `~/kelvin-build/022/focus-lenses/snap/` (1440x900 at scale 2, driven by real Cmd+K input): normal-pic, pic-power, pic-power-esc (Escape restores), pic-unrouted (copy with 105 segments of VCC, /DATA-RB7, /CLOCK-RB6 removed), pic-missing3d (copy with 8 model paths broken: 3 LEDs, 3 TO-92, 2 DIP sockets), pic-highspeed-none, stick-normal, stick-power, stick-highspeed, stick-unrouted-none.

## Not proven

- The View > Focus Lenses submenu is covered by the palette parity test (menu entry resolves and is listed once) but not seen in a snapshot: the flyout opens on hover and the script has no key for it.
- Timing is the debug build on a loaded machine, indicative only.
- Lens sets on real boards for Unrouted and Missing 3D are shown only on modified copies (the demos have none); the engine/app tests use hand-built expectations.
