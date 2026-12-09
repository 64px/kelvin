# Kelvin Autorouter Audit: Evidence, Measurements, and Sources

- **Frozen codebase audited**: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` at commit `98a8c364c`
- **Binary measured**: `/Users/hridyaagrawal/kelvin-build/target-install/release/kelvin` (built cleanly from `98a8c364c`, `/Users/hridyaagrawal/kelvin-build/audit/build.log` ends `Finished release profile [optimized] target(s) in 7m 57s`, `exit 0`)
- **Date**: 2026-12-09
- **Machine**: macOS arm64 (14 CPUs, 48 GB RAM); all benchmark runs executed strictly one `kelvin` process at a time on isolated copies in `/Users/hridyaagrawal/kelvin-build/tmp-audit/neon/runs/`.

---

## 1. Benchmark Methodology & Harness

All new whole-board and targeted runs used `/Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py`, which:
1. Copies `.kicad_pcb`, `.kicad_pro`, `.kicad_prl`, `.kicad_dru`, and `.kicad_sch` (read-only from `/Users/hridyaagrawal/kelvin-ref/kicad/demos/`) into an isolated scratch folder.
2. Launches `kelvin mcp <scratch_pcb>` and executes one `do` script that:
   - Records original designer copper metrics (`totalLen_mm`, `totalVias`, `totalTracks`, per-net lengths) and baseline `kelvin.drc()`.
   - Strips **all tracks and vias** (whole-board mode) or all tracks and vias of target nets (partial mode) via `item.delete`, **keeping footprints, zones, design rules, and net classes intact**.
   - Invokes `kelvin.apply("board.autoroute", { timing: true, explain: true, ... })` with wall-clock timing.
   - Records completion (`routed / connections`), `failed` reasons and necks, field search counters (`cells_expanded`, `cells_stamped`, `tiles`, `rips`), `timing.stages`, `pairs` metrics, post-route `kelvin.drc()`, per-net length ratio vs designer, and worst detour ratio on completed nets.
3. Saves the routed `.kicad_pcb` and full JSON output to `/Users/hridyaagrawal/kelvin-build/tmp-audit/neon/runs/<label>/result.json`.

Exact reproduction commands executed:
```sh
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py ecc83 "/Users/hridyaagrawal/kelvin-ref/kicad/demos/ecc83/ecc83-pp.kicad_pcb" whole 60
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py sonde "/Users/hridyaagrawal/kelvin-ref/kicad/demos/sonde xilinx/sonde xilinx.kicad_pcb" whole 90
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py pic_prog "/Users/hridyaagrawal/kelvin-ref/kicad/demos/pic_programmer/pic_programmer.kicad_pcb" whole 180
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py mixer "/Users/hridyaagrawal/kelvin-ref/kicad/demos/multichannel/multichannel_mixer.kicad_pcb" whole 240
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py stickhub "/Users/hridyaagrawal/kelvin-ref/kicad/demos/stickhub/StickHub.kicad_pcb" whole 240
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py stickhub_pairs "/Users/hridyaagrawal/kelvin-ref/kicad/demos/stickhub/StickHub.kicad_pcb" whole_pairs 240
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py stickhub_usb "/Users/hridyaagrawal/kelvin-ref/kicad/demos/stickhub/StickHub.kicad_pcb" partial_usb 120
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py openair_whole "/Users/hridyaagrawal/kelvin-ref/kicad/demos/openair-max/One-Air-Max.kicad_pcb" whole 360
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py cm5_whole "/Users/hridyaagrawal/kelvin-ref/kicad/demos/cm5_minima/CM5_MINIMA_3.kicad_pcb" whole 90
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py feather_whole "/Users/hridyaagrawal/kelvin-ref/kicad/demos/royalblue54L_feather/RoyalBlue54L-Feather.kicad_pcb" whole 120
python3 /Users/hridyaagrawal/kelvin-build/tmp-audit/neon/bench.py vme_ddr4 "/Users/hridyaagrawal/kelvin-ref/kicad/demos/vme-wren/vme-wren.kicad_pcb" partial_ddr4 120
```

---

## 2. Corpus Inventory (`/Users/hridyaagrawal/kelvin-ref/kicad/demos`)

Surveyed directly from `.kicad_pcb` S-expressions and sibling `.kicad_dru` / `.kicad_sch` files:

| Board | Cu Layers | Footprints | Pads | Segs | Arcs | Vias | Zones | `.kicad_dru` | `.kicad_sch` | Board Class |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | :---: | :---: | --- |
| `ecc83/ecc83-pp.kicad_pcb` | 2 | 15 | 33 | 59 | 0 | 0 | 1 | no | yes | 2L THT / hobby |
| `sonde xilinx/sonde xilinx.kicad_pcb` | 2 | 25 | 108 | 208 | 0 | 3 | 1 | no | yes | 2L THT + SMD digital |
| `pic_programmer/pic_programmer.kicad_pcb` | 2 | 63 | 247 | 370 | 0 | 6 | 1 | no | yes | 2L THT / MCU + pours |
| `complex_hierarchy/complex_hierarchy.kicad_pcb` | 2 | 68 | 165 | 365 | 0 | 0 | 168 | no | yes | 2L hierarchical + pours |
| `interf_u/interf_u.kicad_pcb` | 2 | 25 | 379 | 731 | 0 | 84 | 1 | no | yes | 2L dense bus + connector |
| `multichannel/multichannel_mixer.kicad_pcb` | 2 | 114 | 327 | 576 | 0 | 29 | 6 | no | yes | 2L analog/mixed + repeated channels |
| `stickhub/StickHub.kicad_pcb` | 2 | 94 | 278 | 1113 | 180 | 87 | 5 | no | yes | 2L dense SMD + 8 USB diff pairs |
| `openair-max/One-Air-Max.kicad_pcb` | 4 | 210 | 655 | 1638 | 16 | 410 | 37 | no | yes | 4L mixed/RF/QFN + 37 pours |
| `kit-dev-coldfire-xilinx_5213/...kicad_pcb` | 4 | 160 | 825 | 2934 | 0 | 253 | 3 | no | yes | 4L digital MCU + CPLD/FPGA |
| `tiny_tapeout/tinytapeout-demo.kicad_pcb` | 4 | 309 | 757 | 2143 | 0 | 405 | 2 | no | yes | 4L dense digital + QFN |
| `video/video.kicad_pcb` | 4 | 189 | 2118 | 7932 | 0 | 808 | 2 | no | yes | 4L high-pin-count parallel bus |
| `cm5_minima/CM5_MINIMA_3.kicad_pcb` | 6 | 112 | 633 | 1884 | 200 | 444 | 14 | no | yes | 6L high-speed SBC (HDMI/PCIe/USB) |
| `royalblue54L_feather/RoyalBlue54L-Feather.kicad_pcb` | 8 | 71 | 428 | 943 | 15 | 183 | 269 | no | yes | 8L compact RF/BLE QFN/BGA + pours |
| `jetson-agx-thor-baseboard/...kicad_pcb` | 10 | 1125 | 4862 | 19835 | 2316 | 3235 | 125 | yes | yes | 10L BGA + custom impedance/zone DRU |
| `vme-wren/vme-wren.kicad_pcb` | 12 | 1508 | 6883 | 24858 | 1792 | 4374 | 128 | yes | yes | 12L FPGA BGA + DDR4 length/area DRU |
| `microwave/microwave.kicad_pcb` | 2 | 4 | 8 | 0 | 0 | 0 | 0 | no | no | 2L RF microstrip stub demo |
| `royalblue54L_feather/.../RoyalBlue54L-NFC-Antenna.kicad_pcb` | 2 | 2 | 2 | 112 | 48 | 2 | 0 | no | no | 2L RF loop antenna |

---

## 3. Whole-Board & Targeted Measurements on Commit `98a8c364c`

### 3.1 Whole-board from zero (all tracks and vias stripped; footprints, zones, and rules kept)

| Board | Cu | Connections | Routed (%) | Wall Time | Vias (AR / Orig) | Length mm (AR / Orig, completed ratio) | Worst Detour | DRC Errs After (Orig) | Cells Stamped / Expanded | Outcome & Primary Failure Cause |
| --- | :-: | ---: | ---: | ---: | :---: | --- | --- | :---: | --- | --- |
| `ecc83-pp` | 2L | 14 | 14/14 (100.0%) | 0.21 s | 0 / 0 | 160.7 / 211.0 (0.762x) | 1.136x (`Net-(P4-P1)`) | 0 (0) | 0.81M / 0.43M | Complete, DRC-clean |
| `sonde xilinx` | 2L | 48 | 46/48 (95.8%) | 2.76 s | 1 / 3 | 482.4 / 637.8 (0.825x) | 1.480x (`/CTRL-D3`) | 2 (0) | 22.4M / 5.97M | 2 failed: GND zone split on B.Cu + 103 um too narrow past `VCC` on F.Cu |
| `pic_programmer` | 2L | 86 | 80/86 (93.0%) | 14.45 s | 0 / 6 | 1428.6 / 1745.7 (0.977x) | n/a | 6 (0) | 67.5M / 26.2M | 6 failed: `JP1.2` B.Cu SMD pad blocked (`escape_layers=[]`), 57 um neck past `VCC`, 0.18 mm `VCC` island left unconnected |
| `multichannel_mixer` | 2L | 173 | 157/173 (90.8%) | 33.96 s | 0 / 29 | 1427.3 / 1959.3 (1.037x) | n/a | 19 (12) | 164.9M / 42.5M | 16 failed: GND zone split + 56 failed rip-up attempts (`+12V` blocking by 10–50 um); +3 `starved_thermal` warnings; 0 vias placed |
| `StickHub` (`pairs: false`) | 2L | 124 | 102/124 (82.3%) | 43.86 s | 24 / 87 | 305.7 / 660.3 | n/a | 26 (0) | 164.3M / 11.3M | 22 failed: GND zone splits, `Front solder mask aperture bridges`, narrow necks; GND pads/zones unconnected because `Plan::read` drops `ItemRef::Zone` |
| `StickHub` (`pairs: true`) | 2L | 124 | 104/124 (83.9%) | 72.24 s | 28 / 87 | 398.8 / 660.3 | n/a | 25 (0) | 329.0M / 26.0M | 20 failed; **44.7 s spent just stamping tiles**; `/U1D±` skew 1.694 mm (11x limit), `/U2D±` skew 8.848 mm (59x limit, 46% coupled) |
| `One-Air-Max` | 4L | ~400+ | TIMEOUT | >360.0 s | n/a | n/a | n/a | n/a | n/a | Hard timeout at 360 s; zero anytime result returned |
| `RoyalBlue54L-Feather` | 8L | ~250+ | TIMEOUT | >120.0 s | n/a | n/a | n/a | n/a | n/a | Hard timeout at 120 s; zero anytime result returned |
| `CM5_MINIMA_3` | 6L | ~350+ | TIMEOUT | >90.0 s | n/a | n/a | n/a | n/a | n/a | Hard timeout at 90 s; zero anytime result returned |

### 3.2 Partial / Targeted Failure-Anatomy Runs

| Board & Subset | Cu | Routed | Wall Time | Vias (AR / Orig) | Key Diagnostics Observed |
| --- | :-: | :---: | ---: | :---: | --- |
| `StickHub` (`/D+`, `/D-`, `pairs: true`) | 2L | 4/4 | 1.65 s | 4 / 4 | 35.02 mm vs 37.41 mm, skew 11 nm, 0 DRC errors, **but only 59% coupled** (`coupled_share: 0.59`); 17.6M cells stamped (0.98 s stamp / 1.19 s search) |
| `vme-wren` (9 DDR4 Byte0 nets: `DQ0..7, DM0`) | 12L | 1/9 (11.1%) | 46.04 s | 0 / 18 | **246.0M cells stamped** (16.8 s stamp, 23.6 s search); 6/8 failed with `67 um too narrow for a via of 600 um with a 300 um hole` (`via_sites: 0`) because dead `Spec::sizes` ignored `.kicad_dru` rule `clearance_under_fpga` allowing `400 um / 200 um` vias in `underFPGA`/`underDDR`; 2/8 failed `length_DDR_Byte0` (`33.036 mm > 30.500 mm`) after being trapped on `F.Cu` |

### 3.3 Geometry Quality & "Complete But Not Kept" (`ax-runs/j2/` vs Designer Originals)

Measured directly by parsing segment orientations (`H/V`, `45°`, `non-45°`) and layer distribution on saved `.kicad_pcb` files:

| Board & Run | Segs | Vias | Total Length (mm) | H/V Share | 45° Diagonal Share | Layer Split (mm) |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| `pic_programmer` Designer Original | 370 | 6 | 1745.70 | **73.5%** | 24.0% | B.Cu 1391.0 / F.Cu 354.8 |
| `pic_programmer` `board.autoroute` only (80/86) | 284 | 0 | 1428.61 | **61.7%** | **38.3%** | B.Cu 390.6 / F.Cu 1038.0 |
| `pic_programmer` `j2` (AR + Sonnet 5.5 MCP finish) | 279 | 1 | 1567.44 | **62.2%** | **37.0%** | B.Cu 671.3 / F.Cu 896.1 |
| `sonde xilinx` Designer Original | 208 | 3 | 637.76 | **75.4%** | 24.0% | B.Cu 442.4 / F.Cu 195.4 |
| `sonde xilinx` `board.autoroute` (46/48) | 135 | 1 | 482.44 | **55.9%** | **44.1%** | B.Cu 187.0 / F.Cu 295.5 |
| `StickHub` Designer Original | 1113 (+180 arc) | 87 | 660.25 | **50.1%** | 48.6% | B.Cu 307.4 / F.Cu 352.8 |
| `StickHub` `board.autoroute` (102/124) | 376 | 24 | 305.68 | **40.3%** | **59.7%** | B.Cu 153.8 / F.Cu 151.9 |

External `j2` run (`/Users/hridyaagrawal/kelvin-build/audit/ax-runs/j2/`):
- Sonnet 5.5 agent with Kelvin MCP tools routed `pic_programmer` from 0 copper in **176 s** and **38 tool calls**.
- `board.autoroute {}` laid 284 segments in **16.9 s** and left 6 connections open; agent closed them with `board.route` + manual segments.
- KiCad 10.0.7 DRC on `j2/work/pic_programmer.kicad_pcb`: 0 violations, 0 unconnected, 0 parity.
- Visual inspection of `/Users/hridyaagrawal/kelvin-build/audit/ax-runs/j2/routed-board.png` confirms:
  1. Long diagonal slashes cut directly across DIP sockets (`P3`, `P2`, `U1/U6`, `U5`) and across passives (`C1`, `C2`, `L1`), raising 45° diagonal share from 24.0% to 37.0% (+13 pts).
  2. Inverted layer usage (`F.Cu` 896 mm / `B.Cu` 671 mm vs designer `B.Cu` 1391 mm / `F.Cu` 355 mm) while carving `B.Cu` tracks across the bottom GND pour.
  3. Autorouter faults inside `j2`: bottom-side SMD pad `JP1.2` approached on `top_layer` and never reached; 0.18 mm `VCC` track stub left unconnected to its net; open connections were omitted from the command summary so the agent had to run DRC to discover them.

### 3.4 Determinism Verification (`sonde_det_run1` vs `sonde_det_run2`)

Two consecutive identical runs on `sonde xilinx`:
- Sorted copper segments (`(start)(end)(width)(layer)(net)`): **135/135 identical (`True`)**.
- Sorted vias: **1/1 identical (`True`)**.
- Saved `.kicad_pcb` line diff (after stripping `(uuid "...")`): **209 lines differ** because `Board::tracks` emits newly added tracks in non-canonical UUID/hash order (`Kiid::random()`), producing noisy VCS diffs on identical geometry.

### 3.5 Historical / Published Numbers in Repo (`98a8c364c`)

From `docs/release/0.2.0-router.md` and `docs/progress/perf-pf-route3.md` (note `xtask/src/route_bench.rs:255` `pick_nets` selects ONLY 8 non-zoned 2..8 pad nets):
- `CM5_MINIMA_3` (12 nets only): 25/25 in 3.54 s (`perf-pf-route3.md`: 6.37 s).
- `jetson-agx-thor-baseboard` (8 nets only): 6/8 in 209 s (`perf-pf-route3.md`: 217.93 s, 105.77 s search, **380 M cells expanded**).
- `vme-wren` DDR4 (9 nets): 0/9 in 72.03 s (`perf-pf-route3.md`).
- `One-Air-Max` (60 nets): 131/169 (not timed, +3 `isolated_copper`); `perf-pf-route3.md`: 86/92 in 77.62 s.
- `StickHub` (USB pair): 3/4 in 60.59 s (`perf-pf-route3.md`); task 6 in `docs/progress/v02-ax-eff.md`.

---

## 4. Verified Code Defects in Frozen Commit `98a8c364c`

All file paths are relative to `/Users/hridyaagrawal/Honey/kelvin-wt/audit/`:

| # | File & Line(s) | Symbol | Defect & Measured Consequence |
| :-: | --- | --- | --- |
| D1 | `crates/engine/src/core/pcb_route_limits.rs:24,168` & `pcb_route_auto.rs:664-691` | `Limit::no_pair`, `limit()` | **Dead flag -> infinite loop risk.** When a pair entry (`entry.of.len() > 1`) triggers a non-`Refuse` breach (`Remedy::Elsewhere` or `Remedy::NoVias`), `limit()` sets `limit.no_pair = true` and returns `true` without banning any layer or refusing. Nothing in the codebase reads `limit.no_pair`, so `lay()` re-routes the same pair identically forever. |
| D2 | `crates/engine/src/core/pcb_route_spec.rs:484,513,535` | `Spec::sizes`, `Spec::allows_track`, `Spec::allows_via` | **Dead code.** Never called outside `pcb_route_spec` and its tests. `field_route` uses a single track width & via size from `tool.start()` on the start layer for all layers and regions. Directly causes `vme-wren` DDR4 1/9 failure (forcing 600 um/300 um vias inside `underFPGA`/`underDDR` where `.kicad_dru` specifies 400 um/200 um vias, and ignoring outer vs inner impedance widths). |
| D3 | `crates/engine/src/core/pcb_route_auto.rs:694` & `pcb_route_couple.rs:314-373` | `match_lengths` | **Post-verification unverified mutation.** Pair skew tuning runs *after* the `breaches()` DRC verification loop. Skew meanders can slice copper zones or violate `DiffPairGapOutOfRange`, `DiffPairUncoupledLengthTooLong`, or `LengthOutOfRange` without being caught or rejected. |
| D4 | `crates/engine/src/router/router_tool/field.rs:61-73` | `FieldProbe::Via` | **Inaccurate probe clearance & shape.** Constructs a dummy `Via` with diameter AND drill = `2 * radius` (~1.6 mm), queries colliding obstacles, and calls `item.shape(item.layers().start())`, taking only the start layer's shape even for asymmetric/custom-padstack multi-layer pads and evaluating rules against a giant 1.6 mm drill. |
| D5 | `crates/engine/src/core/pcb_route_field.rs:402,552` | `widest()`, `search_at()` | **Unresponsive cancellation.** Neither inner A* loop checks `job.cancelled()`. Up to 33M cells (3M greed=1 + 30M greed=3) expand synchronously per connection, stalling UI Stop/Cancel for tens of seconds. |
| D6 | `crates/engine/src/core/pcb_route_field/store.rs:21-36` | `TileStore`, `WorldStamp::of` | **Total cache invalidation per connection.** `WorldStamp::of(&worlds.kept)` hashes the entire kept change vector; every newly routed connection invalidates the entire 256 MB tile cache, forcing full re-stamping (44.7 s / 329M cells stamped on 2L `StickHub`; 16.8 s / 246M cells stamped for 9 nets on `vme-wren`). |
| D7 | `crates/engine/src/core/pcb_route_auto.rs` (`Plan::read`) | `connections()` | **Zone endpoints silently dropped.** Filters out `ItemRef::Zone` and `ItemRef::Shape` endpoints from ratsnest edges. Whole-board runs leave GND/power pads unconnected to planes and never stitch disjoint pours (`StickHub` left 26 DRC errors including J1.4 GND to F.Cu GND zone and F.Cu-to-B.Cu GND zone disconnects). |
| D8 | `crates/engine/src/core/pcb_route_tune.rs` | `tune()` | **O(N) board clone & full DRC rebuild in inner loop.** Clones `Board` and rebuilds `DrcBoard` + `DrcEngine` + `from_to_cache` for up to 6 stretches x 2 sides x 3 amplitudes x 4 aim iterations per net. |
| D9 | `crates/engine/src/core/pcb_route_verify.rs:264` | `breaches()`, `BaseFills::missing`, `first_prefix()` | **Heavy zone-refill bisection & stringly keys.** Runs full zone refills during binary search and truncates+re-lays the entire suffix of the run on any breach. Uses `format!("{own:?}")` as a `BTreeMap` key. |
| D10 | `crates/engine/src/router/pns_node/query.rs` & `pcb_route_field.rs` | Same-net collision handling | **Same-net self-crossing.** Both PNS (`different_nets_only: true`) and the field treat same-net copper as free, allowing multi-branch nets to cross themselves (observed on `StickHub` `D19-1`, `D20-1`, `D21-1`). |
| D11 | `crates/engine/src/core/pcb_route_auto.rs` | `Board::tracks` commit ordering | **Non-canonical file ordering.** Fresh tracks get `Kiid::random()` and commit in non-canonical order (209 non-UUID line diffs across identical `sonde xilinx` runs). |
| D12 | `crates/app/src/shell/tools/route/autoroute.rs` & `autoroute_card.rs` | App UI | **Missing workflow controls & pre-run preview.** Requires pre-selected items (no whole-board button); never shows inferred `spec` before running; no `pairs` toggle, no time budget, no live progress/anytime preview, no per-net accept/reject. |

---

## 5. Relevant Engine Assets Already Built in `98a8c364c`

Confirmed directly by reading source files in `/Users/hridyaagrawal/Honey/kelvin-wt/audit/crates/engine/src/`:
- **Unified schematic + PCB model**: `core/design.rs` (`Design` holds `schematic: Option<Schematic>`, `board: Option<(PathBuf, Arc<Board>)>`, `net_settings`, `drc_rules`).
- **Schematic AST, buses & connectivity**: `sch/bus_aliases.rs`, `sch/hierarchy.rs`, `sch/connectivity/{graph,netclass,rule_area,drivers}.rs`, `sch/lib_symbol.rs` (`PowerKind`, pin electrical types & names).
- **Pad metadata synced from schematic**: `pcb/pad.rs` (`Pad::pin_function`, `Pad::pin_type`, `Pad::property: PadProp` including `Bga`/`Testpoint`/`Heatsink`/`Mechanical`, `Pad::pad_to_die_length`, `Pad::pad_to_die_delay`, `Pad::teardrop`, `Pad::zone_layer_overrides`).
- **Existing review heuristics (seed for Intent Engine)**:
  - `ax/review/rails.rs` (power symbol & voltage parsing `volts_of()`, ground/power/signal classification)
  - `ax/review/parts.rs` (Active / Capacitor / Connector / Passive classification reading both `Design::schematic` and `Board::footprints`)
  - `ax/review/power.rs` (power feeders, decoupling capacitor pairing, thin power track check)
  - `ax/review/signals.rs` (crystal loop detection, `interface_of()` for `Usb2`/`Serial`/`Ddr` with TI SPRAAR7J & Intel Agilex 7 skew limits)
  - `ax/review/layout.rs` (solid-pour thermal relief & two-pad SMD tombstoning asymmetry checks)
- **Electrical & physical calculators**:
  - `pcb/impedance.rs` (`track_impedance()` wired to `board_stackup(board)` and `calc::{microstrip,stripline,coupled_microstrip,coupled_stripline}`)
  - `calc/track_width.rs` (IPC-2221 / IPC-2152 `calculate_width_m(current_a, thickness_m, delta_t_c, internal_layer)`)
  - `calc/via_size.rs` (via resistance, ampacity, inductance, capacitance)
  - `calc/electrical_spacing_iec60664.rs` & `calc/electrical_spacing_ipc2221.rs` (high-voltage creepage & clearance)
  - `pcb/length_delay/length_delay_calculation.rs` (propagation delay & time-domain tuning profiles)
- **Ported KiCad 10 PNS router & DRC**: `router/{router_tool,pns_router,pns_node,pns_index,pns_line_placer,pns_diff_pair_placer,pns_shove,pns_walkaround,pns_optimizer,pns_optimizer_dp,pns_meander_placer,pns_dp_meander_placer,pns_meander_skew_placer,pcb_tuning_pattern}` and `pcb/drc/*`.
- **Geometry primitives**: `geom/{rtree,shape_index,poly_containment_index,polygon_triangulation,convex_hull,clipper,nanoflann}.rs`.

---

## 6. Verified External Sources: User Complaints, Products, and State of the Art

### 6.1 Community Complaints & Freerouting / KiCad Workflow Evidence
- Owner-collected complaint dossier: `/Users/hridyaagrawal/kelvin-build/audit/router-user-feedback.md` (hardware engineer quote + 45 grouped KiCad user complaints across 10 categories).
- KiCad.info Forum (*Why do people choose to NOT use the auto-router?*): https://forum.kicad.info/t/why-do-people-choose-to-not-use-the-auto-router/25849
- KiCad.info Forum (*Why product design industry prefer manual routing over autoroute*): https://forum.kicad.info/t/why-product-design-industry-prefer-manual-routing-over-autoroute-for-designing-pcb-layout/23660
- KiCad.info Forum (*Custom rule to avoid acid traps*): https://forum.kicad.info/t/custom-rule-to-avoid-this-type-of-acid-trap/35705
- KiCad.info Forum (*Freerouting plugin failing / modernization*): https://forum.kicad.info/t/freerouting-plugin-failing/42100 and https://forum.kicad.info/t/freerouting-modernization/69547
- Reddit r/KiCad (*Freerouting left a lot of grounds unreachable*, zone/pour conflict): https://www.reddit.com/r/KiCad/comments/5eu7fo/freerouting_left_a_lot_of_grounds_unreachable/
- Reddit r/KiCad (*Problems with Freerouting autorouter / multicore optimization artifacts*, `-mt 1`): https://www.reddit.com/r/KiCad/comments/1lhthlc/problems_with_freerouting_autorouter_way_to/
- EEVblog Forum (*Open Source High Quality Autorouting: Is it possible?*): https://www.eevblog.com/forum/kicad/open-source-high-quality-autorouting-is-it-possible/
- Hacker News (*When the autorouter was removed / dropped from KiCad*): https://news.ycombinator.com/item?id=32394879, https://news.ycombinator.com/item?id=29018778
- EmbeddedEra (*When a KiCad autorouter is worth using*, 2026-09-17): https://embeddedera.com/notes/kicad-autorouter-when-it-works/
- Freerouting GitHub Issues & Releases (Java engine, Andras Fuchs):
  - v2.6.0 Release & PCBench 1,142-board benchmark (released 2026-11-25): https://github.com/freerouting/freerouting/releases/tag/v2.6.0 (Clean boards (with copper planes) rose from 63.5% (725/1142) in v2.5.0 to **90.0% (1028/1142)** in v2.6.0 Tier A 99.8%, Tier B 86.5%, Tier C 80.9%, Tier D stress 31.8%; 13,463.4 s total across 1,142 boards, 14 timeouts).
  - Tracking issue #1285 (*Differential-pair routing, length tuning, and phase matching*, still unimplemented as of v2.6.0): https://github.com/freerouting/freerouting/issues/1285 (also #133, #358)
  - Issue #355 (*Unnecessary vias on 12-layer board with power/ground planes*): https://github.com/freerouting/freerouting/issues/355
  - Issue #461 (*Freerouting 2.1.0 regression & non-deterministic 13–24 unrouted variance*): https://github.com/freerouting/freerouting/issues/461
  - Issue #632 (*Null pointer crash on multi-board panel designs*): https://github.com/freerouting/freerouting/issues/632
  - Issue #1076 (*Unconnected plane pads after KiCad zone refill*): https://github.com/freerouting/freerouting/issues/1076
  - Issue #1154 (*Apply KiCad `.kicad_dru` creepage constraints*): https://github.com/freerouting/freerouting/issues/1154
  - Issue #1201 / PR #1204 (*BGA escape mistaking SO-8 PowerPAD for a 9-pin BGA*): https://github.com/freerouting/freerouting/issues/1201
  - Issue #1281 (*Fixed via inside SMD pad / DRC flag mismatch*): https://github.com/freerouting/freerouting/issues/1281
  - PR #1200 (*KiCad Specctra export omitting netless copper drawings*): https://github.com/freerouting/freerouting/pull/1200
  - Specctra DSN rounded-rectangle 0.761 um polygon approximation mismatch: https://productflo.io/error-index/ai_ecad_freerouting_pull1066
  - DSN missing board minimum track width: https://github.com/freerouting/freerouting/blob/master/docs/command_line_arguments.md

### 6.2 State-of-the-Art Algorithms, Academic Papers & Open-Source / Commercial Routers
- **Freerouting (shape-based expansion rooms, Alfons Wirtz & C++ 2.0.1 rewrite)**:
  - Architecture: https://github.com/freerouting/freerouting/blob/master/docs/architecture.md
  - Room-based gridless expansion explanation: https://tinycomputers.io/posts/the-mathematics-of-pcb-trace-routing.html
  - C++ `freeRouting` v2.0.1+ rewrite (`autoroute2`): https://freerouting.org/freerouting/autorouter-algorithm
- **Specctra / Cadence Allegro PCB Router (Cooper & Chyan Technology, 1989)**: https://en.wikipedia.org/wiki/CCT_Specctra and Finch, Mackenzie, Balsdon, Symonds, *"A Method for Gridless Routing of Printed Circuit Boards"*, 22nd DAC 1984 (cited by Altium Situs: https://resources.altium.com/p/automated-pcb-routing-with-situs-topological-autorouter).
- **TopoR & Topological / Rubber-Band Routing**:
  - S. Yu. Luzin, *"Specifics and Advantages of Flexible Topological Routing"*: https://www.rodina-ru.com/files/eremex/topor/en/Nurnberg.pdf
  - S. Yu. Luzin & O. B. Polubasov, *"Advantages of Isotropic PCB Routing"*, Printed Circuit Design & Fab (2009): https://www.rodina-ru.com/files/eremex/topor/en/Advantages%20%20(1).pdf
  - Topola (open-source Rust topological PCB router): https://codeberg.org/topola/topola and https://topola.dev/
- **PathFinder Negotiated Congestion**:
  - L. McMurchie & C. Ebeling, *"PathFinder: A Negotiation-Based Performance-Driven Router for FPGAs"*, ACM FPGA 1995: https://dl.acm.org/doi/10.1145/201310.201328
  - OrthoRoute (GPU-accelerated PathFinder for KiCad): https://github.com/bbenchoff/OrthoRoute and https://bbenchoff.com/pages/OrthoRoute.html
- **Steiner Topology (FLUTE) & Global / Detailed Routing**:
  - C. Chu & Y.-C. Wong, *"FLUTE: Fast Lookup Table Based Rectilinear Steiner Minimal Tree Algorithm for VLSI Design"*, IEEE TCAD 2008.
  - FastRoute 4.1 (Pan et al.): https://onlinelibrary.wiley.com/doi/10.1155/2012/608362
  - NTHU-Route 2.0 (Chang, Lee, Wang, ICCAD 2008) & CUGR (Liu et al., DAC 2020): https://cwpui.com/doc/c10.pdf
  - V-GR (3D Global Routing with Via Minimization, ASP-DAC 2024): http://www.cse.cuhk.edu.hk/~byu/papers/C191-ASPDAC2024-VGR.pdf
  - TritonRoute (Kahng, Wang, Xu, ISPD 2018 / OpenROAD): https://vlsicad.ucsd.edu/Publications/Conferences/363/c363.pdf
- **BGA Escape / Fanout Routing**:
  - T. Yan & M. D. F. Wong, *"A Correct Network Flow Model for Escape Routing"*, ACM/IEEE DAC 2009: https://dl.acm.org/doi/abs/10.1145/1629911.1630001
  - M. M. Ozdal & M. D. F. Wong, *"Algorithms for Simultaneous Escape Routing and Layer Assignment of Dense PCBs"*, IEEE TCAD 2006: https://doi.org/10.1109/TCAD.2005.857376
  - Ordered escape with differential pairs & thermal blockages (ACM TODAES 2018): https://dl.acm.org/doi/10.1145/3185783
  - SAT-based multi-layer BGA escape (MonoSAT, ICCAD 2016): https://www.cs.ubc.ca/labs/isd/Projects/monosat/monosat_bga_iccad2016.pdf
- **Bus Routing & Length Matching**:
  - M. M. Ozdal & M. D. F. Wong, *"Algorithmic Study of Single-Layer Bus Routing for High-Speed Boards"*, IEEE TCAD: https://www.researchgate.net/publication/3225767_Algorithmic_study_of_single-layer_bus_routing_for_high-speed_boards
  - M. M. Ozdal & M. D. F. Wong, *"A Length-Matching Routing Algorithm for High-Performance Printed Circuit Boards"*, IEEE TCAD: https://www.researchgate.net/publication/3225949_A_Length-Matching_Routing_Algorithm_for_High-Performance_Printed_Circuit_Boards
- **Parallel Routing**:
  - Recursive partitioning ternary tree for parallel negotiated-congestion routing (2024): https://arxiv.org/abs/2407.00009
- **Recent Open-Source KiCad / Web Autorouters**:
  - `tscircuit/autorouting` & Seve Ibarluzea, *"13 things I would have told myself before building an autorouter"* (2025): https://blog.autorouting.com/p/13-things-i-would-have-told-myself and HN discussion https://news.ycombinator.com/item?id=43499992
  - `KiCadRoutingTools` (Rust A* with river & layer-direction awareness): https://github.com/drandyhaas/KiCadRoutingTools
  - `humanizedKicadAutoRouter` (functional blocks -> power -> planned bus corridors): https://github.com/AmbireTech/humanizedKicadAutoRouter
- **AI / Cloud Products Reality Check**:
  - Quilter (*Project Speedrun* i.MX 8M Mini & marketing vs engineer reality): https://www.quilter.ai/blog/pcb-autorouter-was-the-right-idea and Reddit designer discussion https://www.reddit.com/r/ElectricalEngineering/comments/1r7dkwi/our_ai_designed_the_first_autonomously_placed_and/ and https://www.reddit.com/r/embedded/comments/1apyexq/quilter_raises_10m_using_reinforcement_learning/
  - DeepPCB tested by Dave Jones (EEVblog #1535): https://www.eevblog.com/forum/blog/eevblog-1535-deeppcb-ai-autorouting-tested!/ and HN https://news.ycombinator.com/item?id=21660365

---

## 7. Review Round 1 Measurements (2026-12-09)

Reproduced with `/Users/hridyaagrawal/kelvin-build/tmp-audit/neon/round1_probes2.py` and `/Users/hridyaagrawal/kelvin-build/tmp-audit/neon/quick_r1.py` against `/Users/hridyaagrawal/kelvin-build/target-install/release/kelvin` (commit `98a8c364c`, single process at a time).

### 7.1 Measured `LinePlacer` Legalization Cost Per Accepted Connection (`lay_ms / laid`)

| Board | Cu / Pads | `.kicad_dru` Rules | Subset / Mode | `routed / conns` | `laid` | `lay_ms` | `search_ms` | `stamp_ms` | **`lay_ms / laid`** |
| --- | --- | :-: | --- | :---: | ---: | ---: | ---: | ---: | ---: |
| `ecc83-pp` | 2L / 33 | 0 | Whole | 14/14 | 14 | 2.38 ms | 152.5 ms | 6.2 ms | **0.17 ms** |
| `sonde xilinx` | 2L / 108 | 0 | Whole | 46/48 | 55 | 8.48 ms | 2,045.7 ms | 210.9 ms | **0.15 ms** |
| `pic_programmer` | 2L / 247 | 0 | Whole | 80/86 | 102 | 31.47 ms | 12,214.8 ms | 1,107.2 ms | **0.31 ms** |
| `multichannel_mixer` | 2L / 327 | 0 | Whole | 157/173 | 258 | 94.14 ms | 19,797.0 ms | 7,636.6 ms | **0.36 ms** |
| `StickHub` | 2L / 278 | 0 | Whole walk / Whole pairs | 102/124 / 104/124 | 553 / 704 | 1,385.7 / 1,739.9 ms | 27,107 / 55,965 ms | 20,921 / 44,730 ms | **2.51 / 2.47 ms** |
| `StickHub` | 2L / 278 | 0 | 20-net walk / 20-net shove | 29/31 / 30/31 | 31 / 31 | 139.4 / 98.9 ms | 470.6 / 457.1 ms | 409.4 / 396.7 ms | **4.50 / 3.19 ms** |
| `StickHub` | 2L / 278 | 0 | USB diff pair (`DiffPairPlacer`) | 4/4 | 8 | 105.99 ms | 1,189.3 ms | 984.7 ms | **13.25 ms** |
| `One-Air-Max` | 4L / 655 | 0 | 20-net walkaround | 21/21 | 21 | 4.60 ms | 19.5 ms | 17.8 ms | **0.22 ms** |
| `CM5_MINIMA_3` | 6L / 633 | 0 | 20-net walkaround (9 vias) | 25/25 | 25 | 27.93 ms | 177.8 ms | 141.0 ms | **1.12 ms** |
| `RoyalBlue54L` | 8L / 428 | 0 | Tight pour subset | 1/3 | 1 | 10.35 ms | 652.6 ms | 287.4 ms | **10.35 ms** |
| `jetson-agx-thor` | 10L / 4,862 | **5** | 12-net walkaround (12/12) | 12/12 | 12 | **2,021.57 ms** | 46.9 ms | 44.3 ms | **168.46 ms** |
| `vme-wren` | 12L / 6,883 | **11** | 15-net walk / 15-net shove | 15/15 / 15/15 | 15 / 15 | **2,863.9 / 2,357.9 ms** | 127.2 / 126.9 ms | 126.7 / 126.4 ms | **190.93 / 157.20 ms** |
| `vme-wren` | 12L / 6,883 | **11** | 1-net vs 4-net linearity check | 1/1 / 4/4 | 1 / 4 | **200.28 / 804.79 ms** | 6.6 / 37.5 ms | 6.5 / 37.2 ms | **200.28 / 201.20 ms** |

**New Verified Defect `D13` (`crates/engine/src/router/pns_kicad_iface/commit.rs:103-109`):** `KicadIface::committed()` unconditionally returns `false` whenever `self.rules.engine().rules.iter().any(|rule| !rule.is_implicit())`. On every board with custom `.kicad_dru` rules (`jetson-agx-thor`, `vme-wren`), every single accepted connection triggers `Worlds::rebuild()` (`pcb_route_auto.rs:93-101`), cloning the entire `Board` and rebuilding `DrcEngine`, `BoardRules`, `PnsNode`, and `PnsIndex` inside `lay_ns` (`~190–200 ms` linear per commit).

### 7.2 Measured Zone Refill & Local DRC Latencies Today (`zone.fill`, `zone.fill_dirty`, `kelvin.drc.local`)

| Board | Zones | Cold Full `zone.fill` | Warm Full `zone.fill` | Move Big IC (`0.5 mm`) + `zone.fill_dirty` | Move 2-Pad Part (`0.5 mm`) + `zone.fill_dirty` | `kelvin.drc.local` (Big IC) |
| --- | ---: | ---: | ---: | --- | --- | ---: |
| `StickHub` (2L) | 5 | 84 ms | 20 ms | 78 ms (3 zones, `U1` 48p) | 80 ms (1 zone, `C11`) | 36 ms |
| `One-Air-Max` (4L) | 37 | 355 ms | 72 ms | **261 ms** (4 touched zones, `U1` 37p) | **27 ms** (4 touched zones, `D1`) | 53 ms |
| `CM5_MINIMA_3` (6L) | 14 | 453 ms | 56 ms | 451 ms (6 touched zones, `Module301` 102p) | 367 ms (2 touched zones, `C703`) | 146 ms |
| `RoyalBlue54L` (8L) | 267 | 494 ms | 108 ms | 413 ms (44 touched zones, `U5` 67p) | 242 ms (1 touched zone, `C9`) | 103 ms |
| `vme-wren` (12L) | 128 | 6,328 ms | 352 ms | 131 ms (6 touched zones, `IC14` 784p) | 137 ms (6 touched zones, `C532`) | 1,386 ms |

### 7.3 Corpus Connected Net Counts, Netclasses & `.kicad_dru` Inventory (Intent Ground Truth)

- `ecc83-pp`: 13 connected nets, `['Default']`, 0 DRU
- `pic_programmer`: 34 connected nets (111 total w/ unconnected), `['Default', 'POWER']`, 0 DRU
- `sonde xilinx`: 42 connected nets, `['Default']`, 0 DRU
- `StickHub`: 47 connected nets, `['Default']`, 0 DRU
- `multichannel_mixer`: 80 connected nets, `['Default']`, 0 DRU
- `RoyalBlue54L-Feather`: 95 connected nets, `['Default', 'USB_DIFF']` (4 assigns), 0 DRU
- `One-Air-Max`: 156 connected nets, `['Default']`, 0 DRU
- `interf_u`: 173 connected nets, `['Default', 'Power']`, 0 DRU
- `kit-dev-coldfire-xilinx_5213`: 209 connected nets (278 total w/ unconnected), `['Default', 'POWER']`, 0 DRU
- `CM5_MINIMA_3`: 220 connected nets, `['Default', '100ohm', '50ohm', '90ohm']`, 0 DRU
- `jetson-agx-thor-baseboard`: 1,387 connected nets, 7 classes (391 explicit assigns), 5 DRU rules
- `vme-wren`: 1,800 connected nets, 10 classes (72 patterns), 11 DRU rules
