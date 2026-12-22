# Lane 030-xray: voltage loss and heat solver

State on 2026-12-22. Branch `030-xray`, seat `seat-eng2`. Nothing merged or pushed.

## Done

- Copper to mesh to solve (`crates/engine/src/xray/`): filled zones, tracks, arcs, pads, vias and plated holes per copper layer, joined by via barrels.
- Heat on a cell grid: copper and series-part losses, spreading in copper and FR-4, convection and radiation from both faces, resistance rising with temperature.
- Guessed supplies, loads and series parts, each written as `"guessed": true` with a `"reason"`; guesses ranked by how far they move the worst drop.
- `kelvin pcb xray BOARD [--setup FILE] [--save-setup FILE] [--no-heat] [--json] [--mesh]`.
- Agent form: `kelvin ax xray [--setup FILE] [--no-heat] [--project PATH] [--json]`, wired like `kelvin ax diff`. No new MCP tool: `tools/list` is 3447 B under a 3450 B ceiling.

## Gates

- `cargo te xray::`: 6 passed, 0 failed, 1 ignored (the IPC-2152 test below).
- `cargo test -p kelvin-ax --lib ax::`: 105 passed. `cargo test -p kelvin-cli --test help`: 6 passed.
- `cargo check --workspace --all-targets`: finished. comments, dead-pub, dup-fn, swallow, test-bar, file-size: 0. agent-text: ok, hash unchanged. `021-size-check.py`: 0 over.
- Each new test was seen failing with the behaviour broken (conductance x1.01; fuse dropped from the series-part rule; guess reason not written).

## Results against the brief

Exact cases (strip, ring, via stack, two-layer via array): all within 0.5 %.

Glasgow revC3, 76 power pins, against the published table:

| Reference | Within 0.3 mV | Worst | Median |
| --- | --- | --- | --- |
| HyperLynx, from regulator pins (series R x1.02) | 76/76 | 0.185 mV | 0.028 mV |
| KiPI, raw volts | 75/76 | 0.301 mV | 0.109 mV |

- The first run had 67/76 and 68/76. The cause was the input, not the solver: the published list has a 0.1 mA sink on U15.3 and its U15 series part, on the board, is EN (pin 1) and IN (pin 3) on one net. With U15.3 in the series part's input side, the 0.34 A runs where the board says. With only U15.1 there, it runs through the 0.15 mm trace from pin 3 to pin 1 (about 10 mohm) and both tables agree. That the published model joins the series part at U15.1 is my inference from these numbers; the page does not say it. An earlier version of this file blamed the F.Cu trunk trace; that was wrong.
- Second proof: +5V F.Cu loss 2.217 mW against the page's 2.24 mW; In2.Cu 2.428 against 2.44.
- The one KiPI miss is 0.301 mV, on the regulator-ground model the page itself describes.
- Vias: 29/29 matched; median difference 0.3 % from KiPI, 1.8 % from HyperLynx.
- Peak temperature: Kelvin 28.1 C on F.Cu at (59.8, 98.2), HyperLynx 28.5 C, KiPI 31.7 C. The place (FB1) agrees.

Inputs assumed because the page does not give them: via plating 18 um; resistivity 1.724e-8 ohm m at 20 C with 0.00393/K, solved at 25 C; 35 um copper from the board file; regulator outputs 3.3, 1.2, 3.3, 3.3 V and sense points U31 to R34.2 and U14 to R28.2 (read back from published sense voltages); regulator ground pins draw nothing; J1 and J5.43 ground at 0 V; J1 VBUS 5.0 V; J5.44 3.3 V; series resistances from the page; load currents are the page's per-pin values.

IPC-2152 published fit (Brooks and Adam form), still air, 1.78 mm polyimide board (k 0.54 W/mK): **target 10 % missed.** The test is `#[ignore]`d with that reason.

| Trace | Kelvin | Fit | Difference |
| --- | --- | --- | --- |
| 0.5 mm, 1 A | 4.01 K | 5.08 K | -21 % |
| 1 mm, 2 A | 7.81 K | 9.15 K | -15 % |
| 2.5 mm, 4 A | 10.60 K | 12.76 K | -17 % |

Heat in equals heat out. Assumed: 175 x 60 mm board, vertical natural convection 1.42 (dT/L)^0.25, emissivity 0.9. Not tuned.

## Choice of mesher and solver

`spade` 2.15 (MIT/Apache, already in the lock file) for constrained Delaunay with refinement; `faer` 0.24 (MIT), sparse Cholesky only, sequential, so results do not depend on the thread count. Measured on Glasgow, debug build: meshing about 7 s, pad and barrel joining 0.5 s, faer solve 7.6 s, 340,894 triangles, 146,361 unknowns. Whole command 26 s without heat, about 53 s with heat (mesh is built twice with heat).

## Limits and what is left

- Speed target (medium board under 1 s, release build) not measured.
- IPC-2152 gap is open.
- On a board with no setup file the headline drop can rest entirely on a guess (Glasgow: 100.8 mV at U30.C6 is the assumed 0.1 V filter loss). The summary says so under the number.
- Guessed load currents come from pad counts, not datasheets. Fields are read from footprints only, not from the `.kicad_sch`.
- Heat leaves out what regulators and loads dissipate.
- Copper graphic shapes with nets and unflashed pad layers are not handled.

## Downloads (all under `~/kelvin-build/030/xray/`)

| File | Source | SHA-256 |
| --- | --- | --- |
| `kipi-page/page.html` | https://drewsum.github.io/KiPI/hyperlynx-comparison.html | 342eee1a8115c353b01278bc62447c442664d6a0a6f27d87820bb53309459f12 |
| `faer-src/faer.crate` | https://static.crates.io/crates/faer/faer-0.24.4.crate | 5ab6df3dd147fe8d702a288b95bcd8fcc499ab572fc80da6828f60cd4d524d67 |
| `glasgow/glasgow.kicad_pcb` | https://raw.githubusercontent.com/GlasgowEmbedded/glasgow/main/hardware/boards/glasgow/revC3/ (0BSD / Apache-2.0) | 74ef350bc764a48f750a17e71df6bba7364e0d7fbb48d5555e94afa0b0d97c4d |
| `glasgow/glasgow.kicad_pro` | same | 71b492197836293287ef21694be698939b4469dc4f841f2ace86ef808a9bfc35 |
| `glasgow/glasgow.kicad_sch` | same | c1012888c6128e1c48ce0aca270c4774bc4f3f64a04e92e7aa976f4ec624f73e |
| `glasgow/io_banks.kicad_sch` | same | 871b27c026e42c34395cad7960fea74c229f6cbd80f43d022528c668cc731169 |
| `glasgow/io_buffer.kicad_sch` | same | a93788808491110689d7516347938ef9a2724431e031c9e5e1a791665d01ab10 |
| `glasgow/gerber/F_Cu.gtl` | same repository, `revC3/output/glasgow-F_Cu.gtl` | 6bbddbb6e22650718848bf9a9cfe6e7079080d100a21eb092f5e8c49cbb0d53d |

No KiPI source was opened. Only its published result page was read. Nothing downloaded is in the repository.

Rerun the Glasgow comparison: `bash ~/kelvin-build/030/xray/glasgow/run.sh`.
