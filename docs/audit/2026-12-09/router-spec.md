# Kelvin Autorouter Specification

- **Baseline audited**: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`)
- **Measured binary**: `/Users/hridyaagrawal/kelvin-build/target-install/release/kelvin`
- **Raw measurements, logs, and sources**: `/Users/hridyaagrawal/kelvin-build/audit/router-evidence.md`
- **Audience**: Owner (for scope and cut-line sign-off) and Claude Sonnet 5.5 implementation lanes (for step-by-step execution without design ambiguity).

---

## 1. Verdict on Today's Router

Today's Kelvin autorouter (`98a8c364c`) is a **single-net sequential voxel A* prototype wrapped around KiCad's interactive push-and-shove placer**, not a whole-board autorouter. It works on tiny 2-layer boards and small hand-picked subsets of non-zoned signal nets, which is why the repo's benchmark (`xtask/src/route_bench.rs:255`, picking 8 non-zoned 2 to 8 pad nets) made it look healthier than it is. On real unrouted boards from KiCad's own demo corpus, it fails on completion, speed, geometry quality, planes, BGA escape, and high-speed constraints.

### Measured Whole-Board & Targeted Reality (`98a8c364c`)

| Board | Layers | Scope | Completed | Wall Time | Vias (AR / Orig) | DRC Errs After | Why It Failed |
| --- | :-: | --- | :---: | ---: | :---: | :-: | --- |
| `ecc83-pp` | 2L | Whole | 14/14 (100%) | 0.21 s | 0 / 0 | 0 | Clean (trivial THT board) |
| `sonde xilinx` | 2L | Whole | 46/48 (95.8%) | 2.76 s | 1 / 3 | 2 | Split B.Cu GND pour; 103 um neck past `VCC` |
| `pic_programmer` | 2L | Whole | 80/86 (93.0%) | 14.45 s | 0 / 6 | 6 | Blocked B.Cu SMD pad `JP1.2`, 57 um neck, unconnected 0.18 mm stub |
| `multichannel_mixer` | 2L | Whole | 157/173 (90.8%) | 33.96 s | 0 / 29 | 19 | Split GND pour; 56 failed local rips; +3 `starved_thermal`; 0 vias placed |
| `StickHub` (`pairs: true`) | 2L | Whole | 104/124 (83.9%) | 72.24 s | 28 / 87 | 25 | 44.7 s spent re-stamping tiles; GND pads disconnected from zones; USB skew 8.85 mm (59x limit) |
| `One-Air-Max` | 4L | Whole | **TIMEOUT** | >360 s | n/a | n/a | Hard timeout, zero anytime output |
| `CM5_MINIMA_3` | 6L | Whole | **TIMEOUT** | >90 s | n/a | n/a | Hard timeout, zero anytime output |
| `RoyalBlue54L-Feather` | 8L | Whole | **TIMEOUT** | >120 s | n/a | n/a | Hard timeout, zero anytime output |
| `vme-wren` DDR4 Byte0 | 12L | 9 nets | 1/9 (11.1%) | 46.04 s | 0 / 18 | n/a | 6/8 blocked by dead `Spec::sizes` forcing 600 um via in 400 um BGA area; 2/8 over length |

Even when an AI agent finished the last 6 nets of `pic_programmer` (`ax-runs/j2/`, 176 s, 0 KiCad DRC errors), a designer would reject the board: 45-degree diagonal share rose from 24.0% to 37.0%, traces slashed straight across DIP sockets and passives, and the router inverted layer usage onto F.Cu while slicing the B.Cu ground pour.

### Structural Causes (Why Incremental Patching Alone Cannot Reach the Bar)

1. **No global router or negotiated congestion.** `pcb_route_field.rs` runs flat 3D grid A* at a fixed 50 um pitch (up to 33M cells per connection) sequentially one connection at a time. Without a global congestion plan or PathFinder-style history costs, early nets seal channels and late nets exhaust budgets or stall for minutes on 4L+ boards.
2. **Whole-cache invalidation on every net.** `TileStore` (`pcb_route_field/store.rs:21-36`) hashes the full `kept` change list; every single routed connection discards the entire 256 MB tile cache. On `StickHub` (2L), 44.7 s of 72.2 s went purely to stamping 329M grid cells; on 9 nets of `vme-wren`, 246M cells were stamped in 16.8 s.
3. **Zones and planes are invisible to the planner.** `Plan::read` (`pcb_route_auto.rs`) drops `ItemRef::Zone` endpoints, never drops a pad directly to a plane via, and only discovers a cut ground plane after routing via expensive full-board zone refills and bisection (`pcb_route_verify.rs`).
4. **Zero circuit intent and broken rule-area sizing.** The router cannot distinguish a power rail, decoupling cap, clock, DDR lane, or analog signal unless custom `.kicad_dru` rules already exist. Even when `.kicad_dru` area rules DO exist (`vme-wren` `clearance_under_fpga`), `Spec::sizes`, `Spec::allows_track`, and `Spec::allows_via` (`pcb_route_spec.rs:484,513,535`) are dead code, so the field forces board-default widths and vias everywhere.
5. **Verified soundness & scale bugs (`D1`–`D13` in `router-evidence.md`).** `KicadIface::committed()` (`pns_kicad_iface/commit.rs:107`, **D13**) unconditionally returns `false` on any board with custom `.kicad_dru` rules, forcing a full board clone + `PnsNode`/`BoardRules` rebuild on every accepted connection (`168–201 ms/conn` on `jetson`/`vme-wren`); `Limit::no_pair` (`pcb_route_limits.rs:24,168`) is never read (infinite loop risk on pair breaches); `match_lengths` (`pcb_route_auto.rs:694`) mutates copper *after* DRC verification; `FieldProbe::Via` (`router/router_tool/field.rs:61-73`) probes with a 1.6 mm dummy drill on `layers().start()` only; `search_at`/`widest` never poll `job.cancelled()`; same-net tracks cross themselves; `.kicad_pcb` output ordering varies across runs (209 non-UUID line diffs on identical `sonde xilinx` copper).

**Bottom line:** Keep Kelvin's ported KiCad 10 PNS legalizer/shover/optimizer, KiCad DRC engine, unified schematic+board `Design` model, impedance/IPC calculators, and `Spec` rule parser. Replace the sequential 50 um voxel A* loop with a clean multi-stage architecture: **Intent Engine -> Plane/Power & BGA Escape Planner -> 3D PathFinder Global Router -> Corridor-Guided Detailed Router -> Incremental Length/DFM Optimizer**, backed by non-destructive incremental trust and instant cancellation.

---

## 2. Failure-Mode Matrix & Requirements

### 2.1 Comprehensive Failure-Mode Matrix (All Board Classes & Existing Products)

Existing autorouters fail for structural algorithmic reasons that recur across tools. The matrix below maps failure modes across **all 11 board classes** and **12 commercial/open-source routers** (`FR`=Freerouting, `SP`=Specctra/Allegro, `AL`=Altium Situs/ActiveRoute, `TR`=TopoR, `EG`=Eagle, `EE`=EasyEDA, `QU`=Quilter, `DP`=DeepPCB, `FL`=Flux, `JX`=JITX, `PNS`=KiCad interactive PNS).

| # | Board Class / Theme | Symptom | Algorithmic Root Cause | Products Showing It | Kelvin's Architectural Answer | Benchmark / Proof |
| :-: | --- | --- | --- | --- | --- | --- |
| F1 | **2L TH / hobby** | Ugly long diagonals, unnecessary zigzags, inverted layer usage across sockets/passives | Unbiased 8-dir A* / room expansion optimizing pure Euclidean length without H/V bias, courtyard avoidance, or post-route straightening | `FR`, `EG`, `EE`, `DP`, `Kelvin 98a8c` | Layer-direction bias + courtyard-entry penalty + 45°/90° collinearity optimizer (Sec 4.8) | `ecc83-pp`, `sonde xilinx`, `pic_programmer`: H/V share >= 70% (vs 56–62% today) |
| F2 | **Dense SMD 2L** | Stalls at 80–90% routed; tight bottlenecks fail; "Swiss cheese" vias | Greedy sequential net ordering with no global congestion visibility; cheap via cost or blocked rip-up | `FR`, `EG`, `EE`, `FL`, `Kelvin 98a8c` | 3D PathFinder negotiated congestion + Steiner tree splitting + bounded local rip-up + PNS shove (Sec 4.5–4.6) | `StickHub`, `multichannel_mixer`, `interf_u`: >= 98% v1, 100% v2 |
| F3 | **4L / 6L digital with planes** | Ground/power planes chopped into islands; pads left unreachable from pours; hours of runtime | Planner ignores zones as conductors, routes signal tracks on plane layers, and lacks global coarse grid | `FR` (<2.6), `EG`, `EE`, `Kelvin 98a8c` | Plane-first role assignment: zones stay filled, direct pad-to-plane via drops, hard plane-slot penalty, 3D gcell global router (Sec 4.3, 4.5) | `One-Air-Max`, `kit-dev-coldfire`, `tinytapeout-demo`, `CM5_MINIMA_3` |
| F4 | **BGA & fine-pitch escape** | Outer traces sweep across BGA channels blocking inner balls; SO-8 PowerPAD misclassified as BGA; board-default via too wide for BGA pitch | No pre-routing escape reservation; naive pin-count BGA detector; ignoring area-scoped `.kicad_dru` via sizes | `FR` (#1201), `EG`, `EE`, `DP`, `Kelvin 98a8c` | Explicit `PadProp::Bga` + pitch/grid detector; region-aware rule lookup (`Spec::sizes`); network-flow ordered escape before global routing (Sec 4.4) | `vme-wren` DDR4 + `jetson-agx-thor` BGA escape >= 95% v1, 100% v2 |
| F5 | **High-speed (DDR / USB / Eth / MIPI / PCIe)** | Diff pairs uncoupled or wildly skewed; stubs/vias break impedance; byte-lane length mismatch; skew meanders break DRC | Pairs routed as independent nets; no coupled via-pair state; no return-via budget; unverified post-pass meanders | `FR` (#1285), `EG`, `EE`, `TR` (partial), `Kelvin 98a8c` | Intent Engine detects pairs/buses/clocks; coupled `DiffPair` state with via pairs & uncoupled budget; delay-aware (`pad_to_die`) incremental tuning verified inside loop (Sec 4.1, 4.6, 4.7) | `StickHub` 8 USB pairs (skew <= 0.15 mm, >= 80% coupled); `vme-wren` DDR4 Byte0 |
| F6 | **Analog / mixed-signal** | Digital clocks routed parallel beside sensitive analog inputs; AGND/DGND crosstalk; broken star-ground topology | Router treats all non-power nets as equivalent generic connectivity; no aggressor/victim separation matrix | `FR`, `SP` (without heavy manual rules), `AL`, `QU`, `DP`, `FL`, `Kelvin 98a8c` | Intent Engine classifies analog, clock, switch-node, crystal from schematic symbols/pin types; applies guard spacing (3W rule) and crosstalk-penalty grid in global + detailed router (Sec 4.1, 4.5) | `multichannel_mixer` (zero digital/clock parallel runs beside audio inputs); synthetic mixed-signal test |
| F7 | **Power / HV / creepage** | 0.2 mm thin traces on 3A rails; decoupling caps wired in a chain instead of IC-pin-first; mains/HV clearance violated; starved thermals | Net width defaults to signal width when no netclass exists; no schematic voltage/current inference; no IEC 60664 creepage lookup | `FR` (#1154), `EG`, `EE`, `Kelvin 98a8c` | Intent Engine infers rails, voltages, decoupling pairs from `ax/review/{rails,power}` + `calc/{track_width,via_size,electrical_spacing_*}`; wide tracks, parallel vias, pin-first decap routing (Sec 4.1, 4.3) | `pic_programmer` + `One-Air-Max` power width & decap loop checks; synthetic 240V creepage board |
| F8 | **RF / microwave** | Auto-rerouter destroys controlled-impedance microstrip stubs, meanders, or coplanar waveguide vias; adds stubs or unshielded bends | Router cannot distinguish tuned RF geometry from ordinary tracks; no CPW ground-stitching or arc preservation | `FR`, `SP`, `AL`, `TR`, `QU`, `DP`, `FL` | **Honest boundary:** Intent Engine detects RF/antenna nets (coax connectors, stub/arc geometry, RF IC pins), **protects existing RF copper by default**, enforces 50-ohm width + ground via fencing on simple controlled-impedance feeds, and flags distributed/stub/filter RF sections for manual/parametric layout (Sec 2.1 Floor) | `RoyalBlue54L-Feather` RF feed + `microwave` / `NFC-Antenna` zero untouched RF damage |
| F9 | **Pours / split planes** | Signal traces cross plane split boundaries creating EMI antennas; isolated copper islands after refill; pours must be deleted before running | Zones stripped or treated as static obstacles rather than dynamic copper with return-path semantics | `FR` (#1076), `EG`, `EE`, `Kelvin 98a8c` | Plane-continuity field tracks reference plane coverage per gcell; high-speed/clock nets strictly forbidden from crossing plane splits; incremental zone refill + island check (Sec 4.3, 4.9) | `One-Air-Max` (37 pours), `RoyalBlue54L-Feather` (269 pours), `complex_hierarchy` (168 pours) |
| F10 | **Single-layer with jumpers** | Router gives up on non-planar 1L boards instead of inserting 0-ohm jumpers / wire bridges | 3D layer graph has `L=1` with no virtual bridge transition | `FR`, `SP`, `AL`, `EG`, `Kelvin 98a8c` | Optional `single_layer_jumpers` mode models a virtual top bridge layer (`F.Fab` jumper segments) penalized at 8x normal track cost, emitting explicit 0-ohm resistor / wire-bridge footprints at bridge endpoints (v2; planar 1L supported in v1) | Synthetic 1L non-planar test board (v2 gate) |
| F11 | **Re-routing after placement change** | Nudging one IC rips up half the board or produces a totally different layout ("slot machine") | Stateless full-board rerun; non-deterministic tie-breaking; no route-preservation mask | `FR` (#461), `QU`, `DP`, `FL`, `Kelvin 98a8c` | Deterministic canonical ordering + automatic `KeepMask` preserving valid untouched nets + local incremental repair radius around moved footprints (Sec 4.2) | Incremental nudge test on `pic_programmer` & `StickHub`: >= 95% unaffected tracks unchanged |
| F12 | **DFM / manufacturing** | Acid traps (acute angles), unintentional via-in-pad, passive tombstoning (thick trace on one pad), fab-minimum hugging everywhere, vias under silkscreen | Router stops at DRC-legal boundary instead of maximizing manufacturing margin and symmetric pad entry | `FR` (#1281), `EG`, `EE`, `Kelvin 98a8c` | Post-route DFM margin pusher (+25% clearance where slack exists), acid-trap eliminator, symmetric small-SMD entry, via-in-pad guard, silkscreen/mounting-hole via penalty (Sec 4.8) | Zero acid traps, zero unintended via-in-pad, zero tombstoning flags across corpus |
| F13 | **Ecosystem / Specctra / UI** | Java crashes, Wayland/macOS breakage, DSN polygon rounding mismatch, missing net ties/teardrops, blind/buried vias by accident, no explanation on failure, hours with no preview | External Java process over lossy 1989 Specctra DSN/SES bridge; no live checkpointing; no diagnostics | `FR` (#632, PR #1066, #1200), `SP`, `QU`, `DP` | 100% native Rust inside `kelvin-engine` reading live `Design` directly; zero DSN/SES; zero Java; live anytime DRC-clean checkpoints; plain-English blocker & placement advice (Sec 4.9, 7) | Zero external runtime deps; deterministic byte-identical `.kicad_pcb`; cancel <= 200 ms |

#### Honest Floor: What Autorouters Still Cannot Solve Alone (Documented Explicitly)
Per the owner's rule (*"if something truly cannot be done, say so with the proof; that statement is then treated as the floor"*):
1. **Distributed RF / microwave structures & phased-array/antenna matching** (stub tuners, Wilkinson splitters, coupled-line filters, planar spiral/meander antennas): these are electromagnetic field components whose geometry *is* the circuit, not graph connectivity. Kelvin protects them and routes feedlines at target impedance, but does not synthesize distributed RF structures.
2. **Unsolvable or severely crossed placement**: planar crossing number and channel capacity impose hard physical lower bounds (if $N$ nets must cross a cut of width $W < N \cdot (w + s)$ across $L$ signal layers, no routing algorithm can satisfy DRC without moving parts or adding layers). Kelvin detects cut-capacity overflow directly from PathFinder congestion and emits **Placement Advice** naming the exact parts and congested cut rather than spinning indefinitely.
3. **Closed-form global optimality on NP-hard multi-layer PCB routing**: multi-layer rectilinear Steiner routing with obstacles, differential pairs, and length constraints is NP-hard (reduction from 3-SAT / rectilinear Steiner tree). Kelvin guarantees deterministic, DRC-clean, high-quality solutions within bounded time budgets, not provable global wirelength optimality.
4. **Full 3D EM crosstalk / power-delivery impedance (PDN) simulation**: Kelvin enforces geometric SI/PI rules (continuous reference plane, 3W spacing, controlled impedance width, parallel vias, short decap loops) derived from stackup and schematic intent, not full-wave FEM/FDTD field solving.

---

### 2.2 The Three Things That Make an Experienced Designer Keep an Autorouted Board Without Redoing It

Strip away marketing claims and look at why senior hardware engineers throw away 95% of autorouted boards (confirmed across `j2/routed-board.png`, KiCad.info #25849/#23660, EEVblog, and `router-user-feedback.md`). An experienced engineer keeps an autorouted board when and only when **all three** of these hold:

1. **It obeys electrical hierarchy automatically (Intent before Geometry).** Power is routed as power (wide tracks, plane pours, short decap loops, parallel vias), ground planes stay unbroken under high-speed signals, differential pairs stay tight and skew-matched, clocks/analog stay separated, and high-speed buses stay grouped. The engineer does not spend two hours typing net-class rules just to stop the router from putting 0.15 mm traces on a 3 A buck converter or slicing the ground plane under a USB pair.
2. **It looks and manufactures like disciplined human routing (No Cleanup Tax).** Traces follow clean layer-preferred H/V corridors with short 45-degree miters instead of chaotic diagonal slashes across ICs; vias sit cleanly outside courtyards, silkscreen, and mounting holes; clearances hug comfortable DFM margins rather than fab minimums; there are zero acid traps, zero accidental via-in-pad, zero tombstoning stubs, and zero DRC surprises after zone refill. If fixing the router's ugliness takes longer than routing by hand, the router loses.
3. **It earns trust by never breaking human work and letting you steer incrementally.** Existing hand-routed tracks, pours, and verified sections stay byte-identical unless explicitly unlocked; nudging one footprint triggers a localized 2-second repair rather than scrambling the board; re-running is 100% deterministic; stopping early still delivers a clean partial board; and any net that cannot route explains *why* (exact blocker, exact missing um, or exact part to rotate/move) instead of leaving silent ratsnest fragments.

Every architectural choice in Sections 4–7 maps directly to these three pillars.

---

### 2.3 Complete Requirements Catalogue (Every Complaint & Board Class Mapped)

Every single item from `router-user-feedback.md` (Hardware Engineer quote + Categories 1–10) and Section 2.1 is assigned an ID, a requirement, an acceptance test, and a release target (`v1` or `v2`).

#### Category A: Intent Engine & Electrical / SI / PI (Engineer Quote + Feedback Cat 2 & 7)

| Req ID | Source Complaint | Requirement | Measurable Acceptance Test | Target |
| --- | --- | --- | --- | :-: |
| **R1** | Engineer quote / Cat 2.1: cannot tell data lines, clocks, pairs, power, analog, reset, strap apart | **Intent Engine** reads `Design` (schematic + board) before routing and classifies every net into `NetRole` (`Ground`, `Power`, `Decoupling`, `Clock`, `DiffPair`, `HighSpeedBus`, `AnalogSensitive`, `SwitchNode`, `HighVoltage`, `RfProtected`, `ResetStrap`, `Signal`) with inferred constraints, evidence, and confidence score `0.0..1.0`. | Unit & corpus test on `StickHub`, `multichannel_mixer`, `One-Air-Max`, `CM5_MINIMA_3`, `vme-wren`: >= 95% precision/recall on power, GND, USB/PCIe/HDMI/DDR diff pairs, crystals/clocks, decoupling caps, and DDR/parallel buses with zero manual netclass setup. | **v1** |
| **R2** | Engineer quote: user shouldn't type rules per net, but must be able to review/override | Pre-run Intent table is inspectable and editable in App UI and `board.autoroute` (`intent_overrides` JSON patch) before copper is touched; explicit `.kicad_dru` / netclass rules always win over inferred defaults. | Test: explicit `.kicad_dru` rule overrides inferred width/clearance/length; user override patch changes class/width and reflects deterministically in output copper. | **v1** |
| **R3** | Cat 2.2: broken return paths & EMI; planes split by tracks/vias | **Return-Path Continuity**: reference plane layers are reserved for pours; signal routing penalizes plane-layer use (10x) and forbids high-speed/clock/diff-pair nets from crossing plane splits or slots; GND return vias placed near signal layer transitions where plane changes. | DRC + custom `return_path_audit` on `One-Air-Max`, `CM5_MINIMA_3`, `StickHub`: 0 high-speed/clock segments crossing a plane split; 0 newly created disconnected plane islands. | **v1** |
| **R4** | Cat 2.3: poor power & decoupling handling | **Power-as-Power**: decoupling capacitors route IC-pin -> cap-pad -> plane via with shortest loop first (before general signals); power rails use inferred ampacity width (`calc/track_width.rs`) and parallel via stitching (`calc/via_size.rs`) when current > single-via rating. | Audit on `StickHub`, `One-Air-Max`, `CM5_MINIMA_3`: decoupling loops <= 1.25x designer loop length; power nets >= inferred width (or netclass width) except documented pad neck-down. | **v1** |
| **R5** | Cat 2.4: thin power tracks & ignored HV creepage | Auto-size power rails from schematic voltage/part cues when netclass is default; apply `calc/electrical_spacing_iec60664` / `ipc2221` clearance when voltage delta >= 60 V or `.kicad_dru` creepage rule is present. | Synthetic 240 VAC mains-to-LV board test: zero clearance/creepage violations under KiCad DRC + IEC 60664 checker; `pic_programmer` `VCC`/`VPP` tracks >= 0.4 mm. | **v1** |
| **R6** | Cat 7.1: BGA & fine-pitch fanout choked early | **BGA/QFN Escape Planner** runs *before* general routing: detects true BGAs (`PadProp::Bga` or >= 4x4 grid, never SO-8 PowerPAD), respects region-specific `.kicad_dru` via/track sizes (`Spec::sizes`), reserves ordered escape channels via network-flow escape. | `vme-wren` DDR4 Byte0 (12L FPGA BGA) escapes and routes 9/9 (vs 1/9 today); SO-8 PowerPAD regression test does NOT trigger BGA fanout. | **v1** |
| **R7** | Cat 7.2: no length matching / serpentines (DDR, USB, MIPI) | **Length & Skew Closure**: routes diff pairs as coupled objects with via pairs; matches intra-pair skew and byte-lane/bus length/delay (including `pad_to_die_length`/`pad_to_die_delay`) using incremental DRC-verified meanders inside the verification loop. | `StickHub` all 8 USB pairs <= 0.15 mm skew, >= 80% coupled; `vme-wren` DDR4 Byte0 9/9 within `length_DDR_Byte0` bounds and 0 DRC errors. | **v1** |
| **R8** | Cat 7.3: thermal & current (hot parts, parallel vias, thermal reliefs) | Preserve zone thermal reliefs (no new `starved_thermal` warnings vs baseline); place multi-via arrays for high-current layer transitions; widen tracks near high-dissipation/regulator pads when space permits. | `multichannel_mixer`: 0 new `starved_thermal` (vs +3 today); synthetic 5 A buck regulator test places >= 2 parallel stitching vias per layer jump. | **v1** (multi-via array), **v2** (thermal-pad copper widening) |
| **R9** | Failure F6: analog/mixed-signal crosstalk | Enforce 3W spacing (or custom rule) between `Clock`/`SwitchNode`/`HighSpeedBus` aggressors and `AnalogSensitive` victims; avoid parallel runs > 5 mm on adjacent layers without intervening plane. | `multichannel_mixer` + synthetic mixed-signal ADC board: 0 aggressor-victim spacing violations. | **v1** (spacing), **v2** (broadside cross-layer shielding) |
| **R10** | Failure F8: RF protection | Auto-detect RF/antenna nets; protect existing RF copper by default; route single-ended RF feeds at stackup 50-ohm width (`pcb/impedance.rs`) with optional CPW ground-via fence. Distributed RF structures explicitly out of scope (Sec 2.1 Floor). | `RoyalBlue54L-Feather` and `microwave` / `NFC-Antenna`: 0 bytes of existing RF structures modified; 50-ohm feed width within +/- 5% of stackup target. | **v1** (protect + 50-ohm width), **v2** (CPW via fence) |

#### Category B: Trace, Layout & Manufacturing Quality (Feedback Cat 1, 7.4, 8)

| Req ID | Source Complaint | Requirement | Measurable Acceptance Test | Target |
| --- | --- | --- | --- | :-: |
| **R11** | Cat 1.1: excessive vias ("Swiss cheese") | Global router via-cost model + post-route redundant-via elimination keeps via counts near or below designer originals and never clusters vias through plane bottlenecks. | Corpus gate (Sec 3): total vias <= 1.25x designer on 2L/4L+ boards (v1), <= 1.10x (v2). | **v1** |
| **R12** | Cat 1.2: meandering zigzags & diagonal slashes | Preferred H/V layer directions (F.Cu H / B.Cu V or inferred from board aspect), courtyard penalty, and post-route optimizer straightening eliminate gratuitous diagonals and zigzags. | `pic_programmer`, `sonde xilinx`: H/V segment length share >= 70% (matching designer 73.5–75.4% vs 55.9–61.7% today); total length <= 1.15x designer. | **v1** |
| **R13** | Cat 1.3: incomplete routing on moderately dense boards | Negotiated-congestion global router + bounded rip-up completes real 2L/4L/6L boards instead of stalling at 82–93%. | Sec 3 targets: 100% on 2L hobby/medium (`ecc83`, `sonde`, `pic_programmer`), >= 98% on dense 2L (`StickHub`, `multichannel_mixer`), >= 95% on 4L/6L (`One-Air-Max`, `CM5_MINIMA_3`) in v1. | **v1** |
| **R14** | Cat 1.4: cleanup takes longer than hand routing | Composite "keepability" score (0 DRC + H/V ratio + via budget + plane integrity + DFM margin) verified in benchmark suite + human-inspected `--snap` renders of corpus boards. | Visual & quantitative gate on `pic_programmer`, `StickHub`, `One-Air-Max`, `CM5_MINIMA_3` (Sec 3). | **v1** |
| **R15** | Cat 7.4: via clusters under silkscreen / near mounting holes & connectors | Soft keepout penalty around `F.SilkS`/`B.SilkS` refdes text, mounting holes (`NPTH`/M2-M5), and mechanical connector bodies so vias move to open space when slack exists. | Corpus metric: >= 90% drop in vias overlapping refdes silkscreen or within 1.0 mm of mounting hole rim when board has open space. | **v1** |
| **R16** | Cat 8.1: acid traps (acute angles) | Post-route geometry legalizer + PNS optimizer eliminates acute (< 90°) track-to-track and track-to-pad corners (converting to 90°/135° miters or centered pad entry). | Geometry audit across all routed corpus boards: **0 acute (< 89°) copper junctions** introduced by autorouter. | **v1** |
| **R17** | Cat 8.2: unintended via-in-pad | Via placement strictly forbids SMD pad interiors unless explicitly permitted by board/area rule (`via_in_pad` / microvia BGA setting) and flagged in Intent summary. | Corpus DRC + pad-via overlap check: **0 unintended SMD via-in-pad placements** unless enabled. | **v1** |
| **R18** | Cat 8.3: tombstoning on small SMD passives | On two-pad SMD passives (0201–0805), enforce symmetric pad entry width (neck-down power/GND exit within 0.5 mm of pad so both pads see matched thermal mass) using `ax/review/layout.rs` detector. | `ax/review/layout.rs` tombstoning check reports **0 new tombstoning warnings** on `StickHub`, `One-Air-Max`, `CM5_MINIMA_3`. | **v1** |
| **R19** | Cat 8.4: fab minimums hugged everywhere | **DFM Margin Expansion** pass pushes tracks and vias away from DRC minimum clearance toward preferred clearance (`min(1.5 * min_clr, preferred_clr)`) where channel slack permits. | Median track-to-obstacle clearance across non-congested segments >= 1.35x board minimum clearance while preserving 0 DRC errors. | **v1** |

#### Category C: Trust, Workflow, Incremental Routing & Placement Advice (Engineer Quote + Cat 3, 9, 10.5)

| Req ID | Source Complaint | Requirement | Measurable Acceptance Test | Target |
| --- | --- | --- | --- | :-: |
| **R20** | Engineer quote / Cat 3.2: messes up existing work | **Non-destructive by default**: every pre-existing track, via, arc, and zone is in `ProtectMask` unless the user explicitly enables `allow_modify_existing` or selects specific items/nets for reroute. | Partial-route test on all corpus boards: SHA-256 of every untouched track/via/arc/zone S-expression is **100% byte-identical** before and after routing. | **v1** |
| **R21** | Cat 3.2: moving one part rips up whole board | **Incremental Local Repair**: when footprints move or nets disconnect, router identifies only broken/violating segments + a bounded rip-up halo (default 2x footprint bbox) and repairs locally. | Placement-nudge test (shift one IC 2 mm on `pic_programmer` & `StickHub`): repair finishes in <= 3 s and >= 95% of unrelated tracks remain untouched. | **v1** |
| **R22** | Cat 3.3 & Cat 9.3: high setup overhead & cryptic cost knobs | **Zero-setup plain controls**: one click ("Autoroute Board" or "Autoroute Selection") with 3 presets (`Fast`, `Balanced`, `Thorough`) + time budget; no raw heuristic weights exposed in primary UI (advanced weights tucked in JSON/expert panel only). | Cold-start test: running `board.autoroute {}` with zero parameters on unrouted corpus boards completes with inferred Intent and clean presets. | **v1** |
| **R23** | Cat 3.4: ground zone conflicts (must delete pours first) | **Zones Stay Filled**: router operates natively with live copper zones intact, drops vias directly into planes, checks zone connectivity incrementally, and refills zones cleanly before commit. | Whole-board runs on `sonde xilinx`, `pic_programmer`, `StickHub`, `One-Air-Max` with zones intact: 0 unconnected GND-to-zone pads, 0 zone-island regressions. | **v1** |
| **R24** | Cat 9.1: non-deterministic "slot machine" results | **100% Deterministic**: canonical net/pin/edge ordering, deterministic tie-breaking, deterministic seeded UUIDs for newly committed items, and canonical board track serialization order. | Run `board.autoroute` twice on identical copies of `sonde xilinx` and `StickHub`: `.kicad_pcb` output files are **byte-identical** (`diff == 0` including line order). | **v1** |
| **R25** | Cat 9.2: no memory of good sections across reruns | **Accept Per Net / Region & KeepMask**: after a run, user/agent can accept individual nets or a rectangular region and re-run only the remaining nets/regions without manually locking tracks one by one. | Test: accept 60% of routed nets via `accept_nets` / `accept_region`, rerun remainder; accepted nets remain byte-identical while remainder improves. | **v1** |
| **R26** | Cat 3.1 & 10.5: bad placement produces a tangle; beginners need placement feedback | **Placement Advice Engine**: whenever global congestion exceeds channel capacity or ratsnest crossings spike around specific footprints, emit structured `PlacementAdvice` (named footprint, suggested rotation 90°/180° or shift vector, expected crossing/wirelength reduction). | Synthetic 180°-rotated IC test on `sonde xilinx` / `pic_programmer`: router detects crossing spike and recommends rotating the flipped IC with measured crossing drop >= 50%. | **v1** (diagnosis & rotation/congestion advice), **v2** (interactive placement preview) |
| **R27** | Cat 9.4: weak on cutout-heavy outlines, panels, rigid-flex | Polygon-exact board outline + internal cutouts (`Edge.Cuts` multi-loop containment via `geom::poly_containment_index`), multi-board panel isolation (separate connected outline islands never routed across), and per-region layer-stack constraint hooks (rigid-flex zone rules). | Test on cutout-heavy outline + 2-board panel (regression for Freerouting #632): 0 crashes, 0 traces crossing cutouts or inter-panel gaps. | **v1** (cutouts & multi-board panels), **v2** (rigid-flex layer-stack zones) |

#### Category D: Tooling, Stability, Native KiCad Fidelity & Platform (Feedback Cat 4, 5, 6, 10)

| Req ID | Source Complaint | Requirement | Measurable Acceptance Test | Target |
| --- | --- | --- | --- | :-: |
| **R28** | Cat 4.1, 4.2, 6.1, 10.1–10.4: no native router, DSN/SES export bugs, Java/Gatekeeper/Wayland/cloud upload | **100% Native In-Process Rust**: runs directly inside `kelvin-engine` on native `Design` (offline, zero Java, zero Specctra DSN/SES, zero cloud upload, GPL-3.0-or-later clean-room Rust). | `KELVIN_OFFLINE=1` network-check passes (0 network calls); runs identically on macOS arm64, Linux, Windows with zero external binaries. | **v1** |
| **R29** | Cat 4.4 & 6.2: DSN pad rounding mismatches; lost net ties, custom pads, teardrops, complex stackup | Native geometry queries exact `Pad` shapes (roundrect, trapezoid, custom primitives), preserves net ties and existing teardrops intact, and reads native `.kicad_dru` + `BoardStackup`. | Corpus tests on custom pads, net ties, teardrops (`jetson-agx-thor`, `vme-wren`): 0 false clearance errors, 0 damaged net ties or teardrops. | **v1** |
| **R30** | Cat 4.5: unwanted blind/buried vias; annular ring faults on interrupt | Only emit blind/buried/microvias when explicitly enabled in board setup (`BoardDesignSettings::allow_blind_buried_vias` / `allow_microvias`) and allowed by region rule; atomic commit guarantees no partial/corrupted via geometry on stop. | Corpus check: 0 blind/buried/microvias emitted on standard through-hole boards; Stop-mid-run test produces 0 annular-ring or malformed-via DRC errors. | **v1** |
| **R31** | Cat 4.3: multicore optimization artifacts (`-mt 1`) | Parallel routing uses deterministic spatial partitioning with non-overlapping lock-free bounding regions (Sec 4.9) so single-thread and multi-thread runs produce **identical DRC-clean geometry**. | Parallel vs 1-thread equivalence test: 0 DRC differences and identical deterministic output when `threads: 1` vs `threads: N`. | **v2** (parallel), **v1** (deterministic single-thread fast path) |
| **R32** | Cat 5.1, 5.2, 5.3: crashes near completion, freezes on existing copper, hours stuck with bad state on cancel | **Crash-Safe, Responsive Cancel, Anytime Checkpoints**: no panics/unwrap on user geometry; existing copper indexed incrementally in < 500 ms (no freeze); cancellation checked every 2,048 expansions (stops in <= 200 ms); every completed iteration checkpoints the best DRC-clean `Board` so stopping early or hitting `time_budget_s` returns a valid, DRC-clean partial result. | Stress test: cancel at 0.5 s, 2 s, 5 s on `One-Air-Max` and `CM5_MINIMA_3` -> returns cleanly in <= 200 ms with 0 panics and 0 DRC errors on committed tracks. | **v1** |
| **R33** | Cat 6.3: optimizer introduces DRC errors that first pass did not have | Every optimization pass (straightening, via removal, DFM margin push, meander tuning) validates each local move incrementally against KiCad's own `DrcEngine` rules and rejects any violating move immediately; final full KiCad DRC + zone-refill gate verifies zero newly introduced errors before commit. | Zero regressions introduced by optimizer across entire corpus; `match_lengths` moved *inside* verification loop (fixes defect D3). | **v1** |
| **R34** | Failure F10: single-layer boards with jumpers | Planar 1L routing supported in v1; automatic 0-ohm / wire-bridge jumper synthesis for non-planar 1L boards in v2. | Synthetic 1L planar board 100% in v1; synthetic 1L non-planar board 100% with minimal jumpers in v2. | **v1** (planar), **v2** (jumpers) |
| **R35** | Defect D10 + Failure visibility | Strict same-net anti-self-crossing; actionable per-connection failure diagnostics naming exact blocking net/pad/rule, bottleneck gap in um, and suggested fix (never silent omission like `j2`). | `StickHub` `D19-1`/`D20-1`/`D21-1`: 0 self-crossings; every unrouted connection appears in `summary.failed` with non-empty `blocker`, `bottleneck_um`, and `fix`. | **v1** |

*(Note: Every single bullet of `router-user-feedback.md` is explicitly covered: Cat 1 -> R11–R14; Cat 2 -> R1–R5; Cat 3 -> R20–R23, R26; Cat 4 -> R28–R31; Cat 5 -> R32; Cat 6 -> R28–R29, R33; Cat 7 -> R6–R8, R15; Cat 8 -> R16–R19; Cat 9 -> R22, R24–R25, R27; Cat 10 -> R26, R28; Engineer quote -> R1, R2, R20.)*

---

## 3. The Bar: Benchmark Suite, Targets, and Head-to-Head Protocol

### 3.1 Named Corpus Benchmark Suite

All corpus boards live under `/Users/hridyaagrawal/kelvin-ref/kicad/demos/` (read-only originals) plus 4 small synthetic regression fixtures added to `xtask/fixtures/router/` (HV 240V creepage, mixed-signal analog/clock, 180°-rotated IC placement advice, single-layer non-planar).

| Tier | Board | Mode | Layers | Pads / Conns | What It Proves |
| :-: | --- | --- | :-: | :---: | --- |
| **T1 (Small 2L)** | `ecc83-pp` | Whole from 0 | 2L | 33 / 14 | Fast baseline, clean geometry, 0 vias |
| **T1 (Small 2L)** | `sonde xilinx` | Whole from 0 | 2L | 108 / 48 | GND pour continuity, H/V discipline, determinism |
| **T1 (Small 2L)** | `pic_programmer` | Whole from 0 + Nudge | 2L | 247 / 86 | THT+SMD 2L, power sizing, B.Cu SMD pad escape, incremental nudge |
| **T2 (Dense 2L)** | `multichannel_mixer` | Whole from 0 | 2L | 327 / 173 | Analog/mixed separation, repeated channels, thermal reliefs |
| **T2 (Dense 2L)** | `StickHub` | Whole from 0 (`pairs: true`) + Nudge | 2L | 278 / 124 | Dense SMD 2L, 8 USB diff pairs (skew + coupling), live GND zones |
| **T2 (Dense 2L)** | `interf_u` | Whole from 0 | 2L | 379 / ~160 | Dense 2L parallel bus routing + 84-via congestion |
| **T3 (4L/6L Digital)** | `One-Air-Max` | Whole from 0 | 4L | 655 / ~320 | 4L planes + 37 pours + QFN + decoupling loops |
| **T3 (4L/6L Digital)** | `kit-dev-coldfire-xilinx_5213` | Whole from 0 | 4L | 825 / ~400 | 4L MCU + CPLD parallel buses |
| **T3 (4L/6L Digital)** | `CM5_MINIMA_3` | Whole from 0 | 6L | 633 / ~330 | 6L SBC with HDMI/PCIe/USB high-speed pairs + 14 zones |
| **T4 (8L–12L BGA/HS)** | `RoyalBlue54L-Feather` | Whole from 0 (RF protected) | 8L | 428 / ~200 | 8L dense compact board, 269 pours, RF protection |
| **T4 (8L–12L BGA/HS)** | `vme-wren` | Partial: DDR4 Byte0+Byte1 (24 nets) + BGA fanout | 12L | 6883 / 24 nets | `.kicad_dru` area via rules, BGA escape, DDR4 length bounds |
| **T4 (8L–12L BGA/HS)** | `jetson-agx-thor-baseboard` | Partial: 32-net BGA/HS subset | 10L | 4862 / 32 nets | 10L custom impedance DRU, huge board startup & memory cap |
| **T5 (Synthetic)** | `synth_hv_creepage`, `synth_mixed_analog`, `synth_flipped_ic`, `synth_1l_jumpers` | Whole from 0 | 1L–4L | 20–80 | Explicit gates for R5 (HV), R9 (Analog), R26 (Advice), R34 (1L) |

### 3.2 Measured Targets: Today vs v1 (First Release) vs v2 (Release After)

Every target requires **0 new KiCad 10 DRC errors** (after zone refill), **100% byte-identical determinism**, and **0 unintended modifications to existing copper**.

| Benchmark | Today (`98a8c364c`) | **v1 Cut-Line Target** | **v2 Target** |
| --- | --- | --- | --- |
| `ecc83-pp` (2L whole) | 100% / 0.21 s / 0 vias | **100% / <= 0.3 s / <= 0 vias / bends <= 1.25x orig** | 100% / <= 0.2 s |
| `sonde xilinx` (2L whole) | 95.8% / 2.76 s / 2 DRC | **100% / <= 2.0 s / <= 4 vias / len <= 1.05x / bends & diag-cross <= 1.25x / 0 DRC** | 100% / <= 1.0 s / <= 3 vias |
| `pic_programmer` (2L whole) | 93.0% / 14.45 s / 6 DRC | **100% / <= 5.0 s / <= 10 vias / len <= 1.10x / bends & diag-cross <= 1.25x / 0 DRC** | 100% / <= 2.5 s / <= 8 vias |
| `multichannel_mixer` (2L whole) | 90.8% / 33.96 s / 19 DRC | **>= 98% / <= 15 s / <= 35 vias / len <= 1.15x orig / 0 new DRC/thermals** | 100% / <= 8 s / <= 30 vias |
| `StickHub` (2L whole, `pairs: true`) | 83.9% / 72.24 s / 25 DRC / 8.85 mm skew | **>= 98% / <= 20 s / <= 105 vias / all 8 USB pairs <= 0.15 mm skew & >= 80% coupled / 0 DRC** | 100% / <= 10 s / <= 90 vias |
| `interf_u` (2L dense bus) | unmeasured (stalls) | **>= 95% / <= 25 s / <= 110 vias / 0 DRC** | 100% / <= 12 s / <= 90 vias |
| `One-Air-Max` (4L whole, 37 zones) | TIMEOUT (>360 s) | **>= 97% / <= 45 s / <= 1.25x orig vias / len <= 1.15x orig / 0 plane splits / 0 DRC** | 100% / <= 20 s / <= 1.10x vias |
| `kit-dev-coldfire-xilinx` (4L whole) | TIMEOUT | **>= 95% / <= 60 s / <= 1.25x orig vias / 0 DRC** | >= 99% / <= 25 s / <= 1.10x vias |
| `CM5_MINIMA_3` (6L whole, HS pairs) | TIMEOUT (>90 s) | **>= 96% / <= 60 s / <= 1.25x orig vias / HS pairs skew-clean / 0 DRC** | >= 99% / <= 25 s / <= 1.10x vias |
| `RoyalBlue54L-Feather` (8L whole) | TIMEOUT (>120 s) | **>= 95% / <= 45 s / 0 RF copper touched / 0 DRC** | >= 99% / <= 20 s |
| `vme-wren` DDR4 (12L, 9 Byte0 / 24 nets) | 11.1% (1/9) / 46.0 s | **100% on Byte0 (9/9) <= 15 s; >= 95% on 24 nets <= 30 s / all length rules met / 0 DRC** | 100% on full DDR4 + BGA fanout <= 30 s |
| `jetson-agx-thor` (10L, 32-net partial) | 75% (6/8) / 209 s | **>= 95% (31/32) <= 30 s / peak RAM <= 512 MB / 0 DRC** | 100% <= 15 s |
| Worst completed-net detour ratio | 1.48x (sonde) | **<= 1.60x designer (p95 <= 1.25x)** | <= 1.40x (p95 <= 1.15x) |
| Cancel responsiveness | unresponsive (tens of s) | **<= 200 ms with DRC-clean anytime checkpoint** | <= 100 ms |
| Incremental nudge (1 IC moved) | full rerun | **<= 2.0 s (T1–T3 & <= 64p T4) / <= 5.0 s (> 64p BGA), >= 95% unrelated tracks byte-identical** (interactive feel & blind human gate in Sec 10.1 & 10.6) | <= 1 s, >= 98% unchanged |

### 3.3 Head-to-Head Protocol Against Freerouting v2.6.0

To prove Kelvin beats Freerouting honestly on identical inputs (no cherry-picking):
1. **Board set**: All 10 whole-board corpus boards (T1–T4) stripped of all tracks and vias, with footprints, zones, net classes, and `.kicad_dru` intact.
2. **Freerouting pipeline (end-to-end user workflow)**:
   - Run `kicad-cli pcb export specctra` (or Kelvin's KiCad-identical DSN exporter) -> time `t_export`.
   - Run Freerouting v2.6.0 headless (`java -Xmx8g -jar freerouting-2.6.0.jar -de board.dsn -do board.ses -mt 1 --gui.enabled=false`, timeout 300 s; also test default multi-thread to capture `-mt` artifacts) -> time `t_route`.
   - Import `.ses` back into KiCad 10 and refill all zones -> time `t_import`.
   - Run `kicad-cli pcb drc --severity-all --format json` -> count `drc_errors`, `unconnected_items`, `starved_thermals`, `acid_traps`, `diff_pair_skew_failures`, `length_failures`, `plane_split_crossings`.
3. **Kelvin pipeline**:
   - Run `kelvin` (`board.autoroute { preset: "balanced", time_budget_s: 300 }`) on the exact same stripped `.kicad_pcb` -> time `t_kelvin`.
   - Run the exact same `kicad-cli pcb drc --severity-all --format json` + the exact same Python quality scorer (`H/V share`, `total_length / designer`, `vias / designer`, `p95_detour`, `dfm_clearance_margin`, `plane_continuity`, `determinism_diff`).
4. **Win condition for v1**: Kelvin must beat Freerouting v2.6.0 on **every single axis averaged across T1–T4**, and **never lose** on: (a) KiCad 10 post-refill DRC errors (must be 0), (b) diff-pair skew & length closure, (c) total wall time (end-to-end including DSN/SES), (d) H/V visual cleanliness & DFM margin, and (e) determinism.

---

## 4. Architecture

### 4.1 Recommended Pipeline vs Rejected Alternatives

```
Design (Schematic + Board + Stackup + .kicad_dru)
   │
   ▼
[1] Intent Engine & Rule Fusion ──► User/Agent Pre-Run Review & Overrides
   │   (NetRole, width/clr/via/length/skew/plane/group, evidence, confidence)
   ▼
[2] Plane, Power & Decoupling Planner (Zones stay filled!)
   │   (Role assignment to layers, direct plane-via drops, pin-first decaps, wide rails)
   ▼
[3] BGA / QFN / Fine-Pitch Ordered Escape (Network-Flow Channel Reservation)
   │   (Region-aware .kicad_dru microvia/dogbone, ordered escape out to ring boundary)
   ▼
[4] 3D Global Router: PathFinder Negotiated Congestion + FLUTE Steiner + Layer Assignment
   │   (Coarse 3D gcell graph, history+present congestion, plane-slot ban, bus corridors)
   │   ├──► Early congestion overflow? ──► Placement Advice Report
   ▼
[5] Corridor-Guided Detailed Router + First-Class DiffPair/Bus Placer + PNS Shove
   │   (Multi-resolution adaptive search restricted to gcell corridor + incremental TileDeltaIndex;
   │    local rip-up + KiCad PNS LinePlacer/DiffPairPlacer/Shove legalizer; strict anti-self-cross)
   ▼
[6] Incremental Length & Skew Closure (Inside Verification Loop!)
   │   (Delay/length tuning via MeanderPlacer/DpMeanderPlacer/MeanderSkewPlacer in global slack)
   ▼
[7] Post-Route DFM & Geometry Optimizer (Each Move DRC-Verified!)
   │   (Straighten diagonals, remove redundant vias, eliminate acid traps, expand DFM margins,
   │    enforce passive anti-tombstoning symmetry, avoid silkscreen/mounting holes)
   ▼
[8] Incremental Zone Refill, Full KiCad DRC Gate & Deterministic Canonical Commit
       (Anytime best-so-far checkpoint updated after every clean pass; atomic swap on finish/cancel)
```

#### Why This Pipeline (and Why Alternatives Were Rejected)

| Alternative | Why It Works Somewhere | Why Rejected as Kelvin's Primary Engine |
| --- | --- | --- |
| **Pure 50 um voxel A* (today's Kelvin)** | Exact clearance on tiny 2L boards. | $O(\text{Area} \times L / p^2)$ explodes on 4L+ boards (380M cells on 8 nets of Jetson); zero global congestion view; kills cache every net. |
| **Pure Freerouting room-based gridless expansion (no global router)** | Very strong local packing on 2L–4L (90% on PCBench v2.6). | Without a 3D global router, complex multi-layer boards thrash in blind rip-up loops for tens of minutes; hard to coordinate buses, plane-split avoidance, and length-slack reservation globally. |
| **Pure topological / rubber-band routing (TopoR / Topola)** | Superb wirelength & low vias on analog/any-angle 2L boards. | Rubber-band embedding produces curvy any-angle layouts that violate H/V bus expectations on digital/DDR boards, struggles with rigid coupled diff-pair phase matching, and complicates KiCad DRC legalization. (Any-angle topological relaxation can be explored in v2 for 2L analog, not as the core.) |
| **GPU-only massive PathFinder (OrthoRoute)** | Fast on giant uniform Manhattan grids. | Requires discrete GPU / CUDA or complex WebGPU compute portability (breaks `crates/engine` no-GPU rule in `AGENTS.md`), wastes VRAM on uniform fine grids, and still needs a CPU shape-based legalizer for arbitrary KiCad pads/DRU rules. |
| **Learned / RL / Diffusion routers (Quilter, DeepPCB)** | Good marketing demos on constrained subsets. | Cloud-bound, non-deterministic, cannot honor arbitrary `.kicad_dru` expressions or guarantee 0 DRC without a classical search/legalizer backend, slow (hours), opaque when failing. |

**Why Hybrid Global (PathFinder) + Corridor Detailed (Adaptive Shape/Grid + KiCad PNS) wins:**
Global PathFinder solves the **hard NP-complete resource allocation problem** (layer assignment, plane protection, BGA exit channels, bus corridors, congestion negotiation) in **milliseconds to ~3 seconds** on a coarse 3D graph. The detailed router then solves only **narrow corridor subproblems** with an **incremental spatial cache**, reusing Kelvin's already-ported KiCad 10 PNS legalizer/shover/optimizer and exact DRC rules. This is the proven architecture behind commercial VLSI/PCB routers (Cadence Allegro/Specctra hybrid, CUGR + TritonRoute, FastRoute/NTHU-Route) adapted to PCB-specific geometry (45-degree routing, arbitrary pad shapes, copper zones, diff pairs, and `.kicad_dru` rules).

---

### 4.2 Intent Engine (Schematic + Board in One Engine)

Kelvin has a decisive structural advantage over Freerouting, Specctra, and standalone plugins: `crates/engine/src/core/design.rs` holds **both `Schematic` and `Board` inside one `Design`**, along with `net_settings`, `drc_rules`, `BoardStackup`, and electrical calculators.

#### What the Engine ALREADY Has vs What Is MISSING

| Capability | Already Exists in `crates/engine/src/` (`98a8c364c`) | Missing (Must Be Built for Intent Engine) |
| --- | --- | --- |
| Unified Schematic + Board | `core/design.rs` (`Design { schematic, board, net_settings, drc_rules }`) | `core/pcb_route_intent.rs`: fuses schematic graph + board footprints + `.kicad_dru` into typed `DesignIntent` |
| Power & Ground Rails | `ax/review/rails.rs` (`Rails`, power symbols, `volts_of()`), `sch/lib_symbol.rs` (`PowerKind`) | Current estimation from regulator/connector/fuse/FET pins + IPC-2152 width & parallel-via recommendation (`calc/track_width.rs`, `calc/via_size.rs`) |
| Decoupling & Power Feeders | `ax/review/power.rs` (`decoupling`, `fed_by`, thin power check), `ax/review/parts.rs` (`Class`) | Emit explicit `DecouplingPair { ic_pad, cap_pad, rail_net, gnd_net }` priority chains for pin-first routing |
| Interfaces & Diff Pairs | `ax/review/signals.rs` (crystals, `interface_of()` for USB2/Serial/DDR + TI/Intel skew limits), `pcb_route_pairs.rs` (`_P/_N`, `+/-`) | Expand interface detector to PCIe, HDMI/TMDS, MIPI CSI/DSI, Ethernet MDI/RGMII, CAN, RS-485, LVDS, SPI/QSPI, I2C, SDIO, SWD/JTAG; read `sch/bus_aliases.rs` & schematic bus labels (`D[0..7]`, `DQ[0..15]`) |
| Analog / Switch-Node / HV / RF | `calc/electrical_spacing_iec60664.rs`, `calc/electrical_spacing_ipc2221.rs`, `pcb/impedance.rs` (`track_impedance`) | Detect op-amp/ADC/DAC/audio/sensor pins -> `AnalogSensitive`; buck/boost SW/LX/PH pins (`Inductor + Switching IC + Diode/FET`) -> `SwitchNode`; high-voltage domains (`>= 60 V` or AC mains symbols) -> `HighVoltage` + creepage spacing; coax/antenna/RF pins -> `RfProtected` |
| Pad & Die Delay Metadata | `pcb/pad.rs` (`pin_function`, `pin_type`, `property: PadProp::Bga`, `pad_to_die_length`, `pad_to_die_delay`) | Read `pad_to_die_length`/`pad_to_die_delay` into length/delay matching budgets; BGA grid classifier (`BgaSpec`) |
| User/Agent Visibility & Override | None (app never displays `spec`; `board.autoroute` only accepts raw params) | `IntentSummary` DTO with `role`, `constraints`, `evidence: Vec<IntentEvidence>`, `confidence: f32`, plus `intent_overrides` merge layer |

#### Intent Inference Rules & Precedence Hierarchy
Precedence is strict and unambiguous:
1. **Explicit User/Agent `intent_overrides`** (passed to `board.autoroute` or edited in pre-run UI): highest priority.
2. **Explicit `.kicad_dru` custom rules & KiCad net classes** (always respected as hard minimums/maximums; never relaxed by inference).
3. **Schematic + Board Structural Evidence** (`confidence >= 0.80`: power symbols, pin electrical types `PowerIn`/`PowerOut`, schematic bus members, crystal/oscillator topology, diff-pair naming + common IC receiver, `PadProp::Bga`, regulator feedback/SW node topology).
4. **Name & Footprint Heuristics** (`confidence 0.50..0.79`: net names like `CLK`, `USB_DP/DM`, `AIN*`, `VBUS`, `RST`, `BOOT0`). Low-confidence (`< 0.65`) inferences apply only soft preferences (order, H/V grouping) and never impose hard failure-causing constraints unless confirmed by the user.

---

### 4.3 Trust, Non-Destructive Default & Incremental Routing

1. **`ProtectMask` (Default-Locked Existing Copper):** At run start, every existing track segment, arc, via, and zone on the board is tagged `Protected`. The global router treats protected copper as static fixed occupancy; the detailed router and PNS shover treat it as immovable obstacles (`PNS::ITEM::MK_LOCKED`). Only items explicitly in the user's `unlock_nets` / `unlock_region` / `allow_modify_existing: true` set may be moved or ripped.
2. **Automatic `KeepMask` Without Manual Locking:** Each run returns a `run_id` and per-net quality summary. When the user clicks **Keep** on good nets or drags a **Keep Region** (or calls `board.autoroute { keep_nets: [...], keep_regions: [...] }`), Kelvin adds those items to the session's `ProtectMask` and re-routes only the remaining nets/regions, with no manual locking of hundreds of tracks in KiCad properties.
3. **Incremental Local Repair After Placement Change:** When a user moves or rotates footprint(s) $F$, Kelvin computes `RepairScope(F)`:
   - Every track/via connected to pads of $F$ that is now broken, dangling, or violating DRC.
   - Any other net directly colliding with $F$'s new pad/courtyard positions.
   - A configurable local rip-up halo around $F$'s bounding box (default `halo = max(3.0 mm, 0.5 * diag(bbox(F)))`).
   Only connections touching `RepairScope(F)` enter the router; the rest of the board stays byte-identical.
4. **Deterministic Canonical Commit:** All internal maps use `BTreeMap`/`IndexMap` with canonical keys `(net_code, pad_ref, x, y, layer)`. Newly created items receive deterministic UUIDs derived from `blake3(board_fingerprint || canonical_item_key)` (or canonical sort order if random UUIDs are required by upstream KiCad; see Sec 9 Open Question 1). Tracks and vias commit in canonical sorted order so two runs on identical input produce **byte-identical `.kicad_pcb` files**.

---

### 4.4 Plane, Return-Path & Power-as-Power Planner

1. **Zones Stay Filled & Live:** Unlike Freerouting (which forces users to delete pours) and `98a8c364c` (which drops `ItemRef::Zone` from `Plan::read`), Kelvin builds a `PlaneMap` at startup from all copper zones:
   - Identifies dedicated plane layers (layers where >= 55% of board area is covered by one or more power/GND zones) vs mixed signal/pour layers.
   - Computes every pad's **direct plane eligibility**: if a pad belongs to net $N$ and layer $L$ has a zone of net $N$ covering the pad's `(x, y)` (or within `<= 2.5 mm` unobstructed), the pad is satisfied by a **direct via-to-plane drop** (or short stub <= 1.5 mm + via, or direct zone thermal if already on layer $L$), *removing* that pad from the point-to-point ratsnest completely.
   - **Split-plane & Return-Path Grid:** For every gcell on every signal layer $S$, records `ref_plane_net(S, x, y)` from the nearest adjacent plane layer(s) ($S \pm 1$). Crossing a boundary where `ref_plane_net` changes or disappears (a plane slot / anti-pad trench / split) adds a hard penalty (`INF` for `DiffPair`, `Clock`, `HighSpeedBus`; high soft penalty `P_split` for general signals).
2. **Power & Decoupling Order:**
   - **Stage 2A (Decoupling Caps):** Route `IC power/GND pad <-> Cap pad` first using minimum-inductance wide short stubs (`width = max(pad_w * 0.7, net_w)`) and drop immediately to the power/GND planes via adjacent via pair (minimizing loop area).
   - **Stage 2B (High-Current Rails & Multi-Via Stitching):** Compute required track width from `calc/track_width.rs` (default $\Delta T = 10^\circ\text{C}$, outer/inner copper weight from `BoardStackup`) and via count `ceil(I_net / I_via_single)` from `calc/via_size.rs`. Route power trunks with neck-down allowed only within `2 * pad_pitch` of narrow IC pins.
   - **Stage 2C (Thermal Relief & Anti-Tombstoning):** Never route a wide power track directly into one side of a 0201–0805 passive without necking down to `<= 1.2 * opposite_track_width` within `0.5 mm` of the pad, and never block more than 1 spoke of a 4-spoke zone thermal relief.

---

### 4.5 BGA, QFN & Fine-Pitch Escape Planner

1. **Accurate Component Classification (No False Positives):**
   A footprint enters BGA escape if and only if:
   - Any pad has `PadProp::Bga`, **OR**
   - It has `>= 16` SMD pads arranged on a 2D regular grid of at least `4 x 4` rows/columns with pitch `<= 1.27 mm`.
   This eliminates Freerouting #1201 (SO-8 PowerPAD with 8 perimeter + 1 thermal pad is never misclassified). QFN/QFP fine-pitch (`pitch <= 0.65 mm`, `>= 16` perimeter pads) enters perimeter fanout (short perpendicular breakout stub + staggered escape vias if needed).
2. **Region-Aware Rule Resolution (`Spec::sizes` Revival):**
   Before placing any fanout via or stub, query `Spec::sizes_at(net, layer, point)` evaluating KiCad's `.kicad_dru` area rules (`withinArea('underFPGA')`, `withinFootprint(...)`). On `vme-wren`, this immediately unlocks `400 um / 200 um` vias and `0.1 mm` clearance inside `underFPGA`/`underDDR` instead of failing with `67 um too narrow for 600 um via`.
3. **Pattern + Network-Flow Ordered Escape:**
   - **Outer 2 rows** escape directly on the component surface layer (`F.Cu`/`B.Cu`) without vias where spacing allows.
   - **Power/GND balls** drop straight to internal plane layers using quadrant-symmetric dogbones (or via-in-pad if allowed by board/area rules) oriented diagonally away from the BGA center, leaving continuous X/Y routing channels between via rows.
   - **Inner signal balls** are assigned escape layers and boundary exit slots via a **minimum-cost maximum-flow** formulation on the BGA grid graph (Yan & Wong, DAC 2009), extended to keep diff-pair balls adjacent in the same exit channel (ordered escape). Each escaped ball becomes a virtual terminal on the BGA perimeter ring for the Global Router.

---

### 4.6 3D Global Router: PathFinder Negotiated Congestion + FLUTE + Layer Assignment

1. **Coarse 3D Grid (`GlobalGrid`):**
   - Board bounding box divided into square gcells of size `G_CELL = clamp(4 * median_pitch, 0.5 mm, 2.0 mm)` across all $L$ copper layers (capped at `<= 256 x 256` per layer -> `< 1 MB` RAM even on 12-layer `vme-wren`).
   - Each horizontal/vertical gcell boundary edge $e$ has **exact physical track capacity** $C(e) = \lfloor \frac{\text{free\_edge\_length}(e)}{w_{\text{nom}} + s_{\text{nom}}} \rfloor$ computed by subtracting fixed obstacles (pads, cutouts, protected tracks, mounting holes, keepout zones). Dedicated plane layers get $C(e) = 0$ for normal signals (only vertical via edges pass through them).
   - **Preferred Routing Directions:** Alternating H/V per signal layer (2L: F.Cu H / B.Cu V or auto-picked by majority ratsnest orientation; 4L+ signal layers strictly alternate H/V). Wrong-way edges remain legal at `3.0x` cost so short jogs never force unnecessary vias.
2. **Multi-Pin Topology (Steiner Trees & T-Junctions):**
   - For nets with `<= 9` terminals (95%+ of nets), construct a Rectilinear Steiner Minimal Tree (RSMT) using a compact **FLUTE lookup table** (degrees 2–9, Chu 2008, ~150 KB static table) biased to avoid congested gcells and keepout cutouts.
   - For nets with `> 9` terminals, build a Prim MST followed by iterated 1-Steiner / Prim-Dijkstra refinement (configurable shallow-light tree parameter $\alpha$ for timing-critical clocks/reset buses to minimize source-to-sink delay).
   - Decompose each Steiner tree into 2-pin **subnets**; Steiner vertices are true copper T-junctions resolved dynamically during detailed routing.
3. **PathFinder Negotiated Congestion Loop (McMurchie & Ebeling, 1995):**
   - Edge traversal cost in iteration $t$:
     $$\text{cost}_t(e) = \big(b(e) + h_t(e)\big) \cdot p_t(e) + \text{via\_cost}(e) + \text{split\_pen}(e) + \text{crosstalk\_pen}(e)$$
     where:
     - $b(e)$: base geometric length (`1.0` preferred dir, `3.0` wrong-way, `1.8` inside IC courtyard).
     - $p_t(e) = 1 + p_{\text{fac}}(t) \cdot \max\big(0,\, \text{demand}(e) + w_{\text{net}} - C(e)\big)$ (present overflow penalty, ramp $p_{\text{fac}}(t) = 0.5 \cdot 1.5^{\min(t, 12)}$).
     - $h_t(e) = h_{t-1}(e) + h_{\text{fac}} \cdot \max\big(0,\, \text{demand}(e) - C(e)\big)$ (cumulative history penalty, $h_{\text{fac}} = 0.8$).
     - $\text{via\_cost}(e)$: `4.0` on 4L+, `7.0` on 2L (strong anti-Swiss-cheese bias); `+6.0` if gcell overlaps refdes silkscreen or mounting-hole halo; `INF` if via forbidden in gcell.
     - $\text{split\_pen}(e)$: `INF` for `DiffPair`/`Clock`/`HighSpeedBus` crossing a reference plane split; `12.0` for normal signals.
     - $\text{crosstalk\_pen}(e)$: `+8.0` if gcell already carries an incompatible class (`Clock`/`SwitchNode` vs `AnalogSensitive`).
   - **Net Ordering Inside Each Iteration:** Fixed deterministic priority tiers: (1) Decoupling & Power trunks, (2) High-speed Diff Pairs & Clocks, (3) Buses (routed as grouped ribbons reserving `k * track_slots` together), (4) Critical/Length-constrained nets, (5) General signals ordered by ascending bounding-box half-perimeter (HPWL) + criticality.
   - **Termination & Placement Advice Trigger:** Converges when total edge overflow $= 0$ (typically 5–25 iterations, `< 2 s` on 4L–6L boards). If overflow remains $> 0$ after `max_iters = 40`, the congested cut edges identify the exact physical bottleneck and feed the **Placement Advice Engine** (Sec 4.9).

---

### 4.7 Corridor-Guided Detailed Router, Diff Pairs, Buses & Incremental Spatial Cache

This stage replaces today's slow whole-board 50 um A* and fixes `TileStore` invalidation (Defect D6).

1. **Incremental Spatial Obstacle Cache (`TileDeltaIndex`):**
   - Instead of hashing the entire `kept` change list and throwing away 256 MB after every net (`pcb_route_field/store.rs`), maintain a **persistent tiled spatial index** (tile size `32 x 32` cells, multi-resolution: coarse `100 um` / fine `25 um` near fine-pitch pads/BGAs) plus an **exact `RTree<ObstacleEntry>`** (`geom::rtree`).
   - When a net commits or rips up segments/vias, **only the tiles intersecting the modified items' bloated bounding boxes** (typically 2–15 tiles, `< 0.2 ms`) are marked dirty and restamped incrementally.
   - **Rule-Area Accurate Clearance:** Every obstacle query uses `Spec::clearance_between(net_a, net_b, layer, point)` and `Spec::sizes_at(net, layer, point)` (reviving dead `Spec::sizes`/`allows_track`/`allows_via` and replacing `FieldProbe::Via`'s 1.6 mm dummy via, fixing D2 & D4).
2. **Corridor-Restricted Search + Progressive Expansion:**
   - Given a subnet's global route (a sequence of 3D gcells), define a **search corridor** expanding each gcell by `halo = 1 gcell` (widening to `2 gcells` -> `full bbox` only if blocked).
   - This reduces search area by **15x to 80x** on 4L–12L boards (`vme-wren`, `jetson`, `One-Air-Max`), slashing cell expansions from 380M to `< 2M`.
   - **Same-Net Anti-Self-Crossing (fixes D10):** Existing segments of the same net are valid *connection targets* (T-junctions at endpoints/Steiner nodes) at 90°/135° angles, NOT transparent free space to cross over arbitrarily.
3. **Local Conflict Resolution (PNS Shove -> Bounded Local Rip-Up):**
   - **Pass 1 (Zero-conflict corridor search + Direct-Emission Fast Path, PNS on conflicts only):** Route inside corridor using exact clearance; emit canonical 45°/90° tracks/vias directly (`pcb_route_fast_emit.rs`) and validate via `RTree` + local `DrcEngine` (`< 0.3 ms/conn`, Sec 10.5). Invoke KiCad's `LinePlacer` / `Shove` only when a breakout or obstacle conflict needs walkaround or gentle shove of *unlocked* tracks (never touching `ProtectMask`).
   - **Pass 2 (Bounded Local Rip-Up & Reroute):** If blocked, run an obstacle-ignoring min-crossing search inside the corridor to identify the exact minimum-cost set of **unlocked** blocking nets (`<= 4` nets, never `ProtectMask`). Rip those nets, increment their negotiated rip-up history penalty, route the blocked net first, then re-route the ripped nets. Reject the swap if net completion decreases or DRC fails.
4. **First-Class Differential Pairs (including Via Pairs):**
   - Route pairs as a single coupled centerline state `(x, y, layer, dir)` carrying effective coupled envelope width `W_env = 2 * w_pair + gap_pair + 2 * clr` on every layer (reading layer-specific widths/gaps from `Spec::sizes_at` or stackup impedance calculator `pcb/impedance.rs`).
   - **Via Pairs:** When transitioning layers, place a symmetric pair of vias (`via_pitch = max(via_dia + clr_via, gap_pair + w_pair)`) oriented perpendicular to travel direction (or 45° staggered in tight BGA channels), optionally paired with 1–2 adjacent GND return vias when transitioning between different reference planes.
   - **Dynamic Uncoupled Budget:** Track exact uncoupled length near asymmetric pad entries; hand the coupled centerline to KiCad's `DiffPairPlacer` (`crates/engine/src/router/pns_diff_pair_placer.rs`) for exact corner/pad-entry legalization. Fix `Limit::no_pair` (D1) so pair failure cleanly degrades or reports exact blocker instead of looping.
5. **Bus Routing (River / Ribbon Grouping):**
   - Nets sharing a `BusGroupId` (inferred from schematic bus aliases `D[0..7]`, `DQ[0..7]`, `ADDR[0..15]` or parallel pin ordering) share a single **global corridor** and are routed sequentially in monotonic pin order (outermost lane first, then tight parallel packing at `w + s_bus`), preserving uniform spacing and matching layer transitions.

---

### 4.8 Length & Skew Closure (Inside Verification Loop)

Fixes Defects D3 and D8:
1. **Unified Delay + Length Model:** Evaluate both physical length (`mm`) and propagation delay (`ps`, incorporating per-layer dielectric $v_p$ from `BoardStackup` + `Pad::pad_to_die_length` / `Pad::pad_to_die_delay` via `pcb/length_delay/`).
2. **Slack Reservation:** During global routing, nets with `min_length` or group-match targets prefer straighter layers and record open adjacent gcells as `MeanderSlackZones`.
3. **Intra-Pair Skew First, Then Inter-Net Group Match:**
   - **Intra-pair skew:** Use KiCad's `DpMeanderPlacer` / `MeanderSkewPlacer` (`crates/engine/src/router/pns_meander_skew_placer.rs`) near the source of skew (pad breakout or corner asymmetry), NOT at the far end of the board.
   - **Bus / byte-lane length match:** Use `MeanderPlacer` (`pns_meander_placer.rs`) in reserved slack segments with amplitude `<= 3 * gap` and rounded/45° trombone bends to prevent self-coupling.
4. **Fast Incremental Verification (Eliminating Full Board Clones):** Instead of cloning the entire `Board` and rebuilding `DrcBoard` + `DrcEngine` per meander attempt (`pcb_route_tune.rs`), check candidate meanders against `TileDeltaIndex` + `RTree` + local `PnsNode` clearance first (`< 0.1 ms` per candidate), and run incremental `DrcEngine` check ONLY on accepted candidates **before** the final verification gate (eliminating D3).

---

### 4.9 Post-Route DFM Optimizer, Verification, Placement Advice, Determinism & Parallelism

1. **Post-Route DFM & Geometry Optimizer (Every Move Locally DRC-Checked):**
   Run in 5 deterministic passes, reverting any single net edit that introduces a DRC violation or zone split:
   - **Pass O1 (Straighten & Diagonal Cleanup):** Apply KiCad's `Optimizer` (`pns_optimizer.rs` + `pns_optimizer_dp.rs`) with `MERGE_OBTUSE` and `SMART_PADS`, plus a custom collinearity collapse that converts gratuitous long 45° diagonal slashes into clean H/V + short miter corners (`miter <= 1.5 mm` unless space requires longer).
   - **Pass O2 (Redundant Via Elimination):** For every via pair on a single net whose intermediate segment can be pushed onto the adjacent layer without collision or plane-split crossing, collapse the via pair.
   - **Pass O3 (Acid-Trap & Acute-Corner Elimination):** Scan all track-to-track and track-to-pad junctions; any angle `< 89°` is converted to centered orthogonal entry or a 135° mitered T-junction.
   - **Pass O4 (DFM Clearance Margin Expansion):** For every segment/via in open space where nearest obstacle distance `< preferred_clearance` (`min(1.5 * min_clr, min_clr + 0.15 mm)`), nudge centerline perpendicular away from the tightest neighbor (bounded by `PnsShove` / `RTree` check) so routes stop hugging fab minimums.
   - **Pass O5 (Anti-Tombstoning & Silkscreen Polish):** Neck down wide power entries within `0.5 mm` of small 2-pad SMD passives (`0201–0805`); nudge vias off `F.SilkS`/`B.SilkS` refdes bounding boxes where `<= 0.5 mm` shift is DRC-free.
   - Existing **teardrops** and **net ties** are never stripped or mutated.
2. **Verification Gate:**
   - Incremental zone refill on touched zones only during inner passes; **one full zone refill + full KiCad 10 `DrcEngine` check** at checkpoint/commit boundaries.
   - If any new DRC error or newly isolated zone island appears, localize the offending net(s) directly from the DRC violation's item UUIDs (instead of O(N log N) full-refill prefix bisection in `pcb_route_verify.rs`), rip only the offending net(s), and re-route with the violated constraint tightened.
3. **Placement Advice Engine (`PlacementAdvice`):**
   - Triggered automatically whenever (a) any net fails to route, or (b) PathFinder congestion exceeds `1.5x` cut capacity, or (c) ratsnest crossing density around a footprint exceeds `2.5 * pad_count`.
   - For each bottleneck footprint $F$ (respecting `locked` / fixed connectors/mounting holes): evaluate virtual rotations `90°, 180°, 270°` and local shifts ($\pm 2\text{ mm}$) purely on the ratsnest + global congestion model (`< 5 ms` per part). Emit top 3 actionable recommendations: e.g., `"Rotate U3 by 180 deg -> reduces local ratsnest crossings from 18 to 4 and opens 0.45 mm channel for /DATA[0..7]"`.
4. **Cancellation, Time Budget & Anytime Checkpoints:**
   - Every inner loop (`PathFinder` edge relax, detailed A* pop, PNS attempt, optimizer pass) checks `job.cancelled() || clock.elapsed() >= budget` every `2,048` iterations (`< 5 ms` cadence -> stops in `<= 200 ms`).
   - Maintain `best_clean: Option<RouteCheckpoint>` storing the highest-completion **DRC-verified** delta (`routed_count`, `total_vias`, `total_len`, `delta_items`). Stopping early or timing out commits `best_clean` atomically, never half-baked or DRC-broken copper.
5. **Parallelism & Memory Budget:**
   - **v1:** Fast deterministic single-threaded execution (global PathFinder `< 2 s` + corridor detailed routing `< 15–60 s`) keeps implementation simple, bug-free, and 100% deterministic.
   - **v2:** Deterministic recursive spatial partitioning (ternary tree over board X/Y median cuts, arXiv:2407.00009): nets whose corridor bboxes lie strictly inside disjoint child partitions route in parallel via `rayon`, while nets crossing the cut route deterministically after child partitions join. Produces **bit-identical** results for `threads=1` and `threads=N`.
   - **Memory cap:** `GlobalGrid <= 4 MB`, `TileDeltaIndex` bounded LRU of `<= 128 MB`, `RTree` + `PnsNode` `<= 128 MB`, total router working set **<= 512 MB** even on 12L `vme-wren` / 10L `jetson-agx-thor`.

---

## 5. Data Structures & Algorithms

### 5.1 Core Types (`crates/engine/src/core/pcb_route_intent.rs` & `pcb_route_global.rs`)

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NetRole {
    Ground,
    Power,
    Decoupling,
    DiffPair,
    Clock,
    HighSpeedBus,
    AnalogSensitive,
    SwitchNode,
    HighVoltage,
    RfProtected,
    ResetStrap,
    Signal,
}

#[derive(Clone, Debug)]
pub struct IntentEvidence {
    pub source: &'static str, // "dru_rule" | "netclass" | "sch_power_sym" | "sch_bus" | "pin_type" | "footprint_topology" | "net_name"
    pub detail: String,
    pub weight: f32,
}

#[derive(Clone, Debug)]
pub struct NetIntent {
    pub net_code: i32,
    pub net_name: String,
    pub role: NetRole,
    pub confidence: f32,                 // 0.0..=1.0
    pub evidence: Vec<IntentEvidence>,
    pub priority_tier: u8,               // 0=decap, 1=power, 2=diffpair/clk, 3=bus, 4=hs, 5=signal
    pub min_width_nm: i64,
    pub pref_width_nm: i64,
    pub min_clearance_nm: i64,
    pub pref_clearance_nm: i64,
    pub target_impedance_ohm: Option<f64>,
    pub est_current_a: Option<f64>,
    pub est_voltage_v: Option<f64>,
    pub min_vias_per_jump: u8,           // >= 2 for high-current power nets
    pub pair_mate: Option<i32>,          // net_code of diff-pair complement
    pub max_skew_nm: Option<i64>,
    pub max_uncoupled_nm: Option<i64>,
    pub length_min_nm: Option<i64>,
    pub length_max_nm: Option<i64>,
    pub delay_group: Option<String>,
    pub bus_group: Option<String>,
    pub forbid_plane_split: bool,
    pub protect_existing: bool,          // true by default; always true for RfProtected
    pub aggressor_class: u8,             // bitmask: 1=clock, 2=sw_node, 4=hs_bus
    pub victim_guard_mask: u8,           // requires 3W clearance from matching aggressor bits
}

#[derive(Clone, Debug)]
pub struct GEdge {
    pub capacity: u16,                   // physical track slots after static obstacles
    pub demand: u16,                     // currently routed global demand (in track-slot units)
    pub history: f32,                    // PathFinder cumulative history penalty h_t(e)
    pub preferred_dir: bool,             // aligns with layer H/V bias
    pub crosses_plane_split: bool,       // reference plane net changes across edge
    pub in_courtyard: bool,
    pub near_silk_or_hole: bool,
    pub aggressor_bits: u8,              // active aggressor classes currently occupying edge
}

#[derive(Clone, Debug)]
pub struct GlobalGrid {
    pub origin_nm: V2,
    pub cell_nm: i64,                    // clamp(4 * median_pitch, 500_000, 2_000_000)
    pub nx: u16,
    pub ny: u16,
    pub layers: Vec<LayerId>,            // active Cu layers
    pub layer_is_plane: Vec<bool>,
    pub layer_pref_h: Vec<bool>,
    pub h_edges: Vec<GEdge>,             // [l * ny * (nx - 1) + y * (nx - 1) + x]
    pub v_edges: Vec<GEdge>,             // [l * (ny - 1) * nx + y * nx + x]
    pub via_edges: Vec<GEdge>,           // [(l * ny + y) * nx + x] between layer l and l+1
    pub ref_plane_net: Vec<i32>,         // [l * ny * nx + y * nx + x], 0 if no adjacent ref plane
}

#[derive(Clone, Debug)]
pub struct FailureDiagnostic {
    pub net_name: String,
    pub from_pad: String,
    pub to_pad: String,
    pub reason: FailureKind,             // BlockedChannel | ViaTooLarge | PlaneSplit | LengthUnsatisfiable | TimeBudget
    pub blocker: String,                 // exact net/footprint/rule name
    pub bottleneck_um: Option<i64>,
    pub required_um: Option<i64>,
    pub suggested_fix: String,
}

#[derive(Clone, Debug)]
pub struct PlacementAdvice {
    pub footprint_ref: String,
    pub action: String,                  // e.g. "Rotate 180 deg" or "Shift +1.5 mm X"
    pub reason: String,
    pub crossing_reduction: i32,
    pub overflow_reduction: i32,
}
```

### 5.2 Non-Trivial Algorithms (Pseudocode, Constants & Complexity)

#### Algorithm 1: Intent Inference & Rule Fusion (`infer_intent`)
- **Complexity:** $O(|P| + |N| + |R_{\text{dru}}|)$ (< 30 ms even on 12L `vme-wren` with 6,883 pads).
- **Invariants:** Explicit `.kicad_dru` / netclass bounds are never weakened; `confidence < 0.65` never creates hard constraints that can fail routing.

```text
function infer_intent(design: &Design, overrides: &IntentOverrides) -> DesignIntent:
  1. base = Spec::read(design.board, design.drc_rules, design.net_settings)
  2. stackup = board_stackup(design.board)
  3. rails = ax::review::rails::detect(design)          // existing power symbols + volts_of()
  4. parts = ax::review::parts::classify(design)        // existing Active/Cap/Conn/Inductor/Passive
  5. decaps = ax::review::power::decoupling(design)     // existing IC-pin <-> Cap pairing
  6. pairs = merge(pcb_route_pairs::detect(board), sch_diff_pairs(design.schematic))
  7. buses = detect_buses(design.schematic.bus_aliases, board.nets) // D[0..7], DQ[0..15], A[0..15]

  for each net in board.nets (canonical order by net_code):
    ni = default_from_netclass(net, base)
    if net in rails.grounds:
      ni.role = Ground; ni.priority_tier = 1; ni.confidence = 0.98
    else if let Some(v) = rails.voltage(net):
      ni.role = Power; ni.priority_tier = 1; ni.est_voltage_v = Some(v)
      ni.est_current_a = estimate_rail_current(net, parts) // regulator/fuse/connector cues, default 1.0 A
      w_ipc = calc::track_width::calculate_width_m(ni.est_current_a, cu_thick, delta_t=10C, inner=false)
      ni.pref_width_nm = max(ni.min_width_nm, clamp(w_ipc, 300_000, 1_500_000))
      ni.min_vias_per_jump = ceil(ni.est_current_a / via_ampacity(ni.via_drill))
      if abs(v) >= 60.0:
        ni.role = HighVoltage
        ni.min_clearance_nm = max(ni.min_clearance_nm, calc::electrical_spacing_iec60664::clearance(v))
    else if net in pairs:
      ni.role = DiffPair; ni.priority_tier = 2; ni.forbid_plane_split = true
      iface = detect_hs_interface(net, parts, schematic) // USB2/PCIe/HDMI/MIPI/ETH/LVDS/CAN
      ni.target_impedance_ohm = iface.z_diff             // 90 ohm USB, 100 ohm ETH/HDMI/MIPI, 85 ohm PCIe
      ni.max_skew_nm = base.pair_skew(net).or(iface.default_skew_nm) // e.g. 150_000 nm USB2
      ni.pref_width_nm = solve_coupled_width(stackup, ni.target_impedance_ohm, fallback=ni.min_width_nm)
    else if is_crystal_or_clock(net, parts, schematic):
      ni.role = Clock; ni.priority_tier = 2; ni.forbid_plane_split = true; ni.aggressor_class = 1
    else if is_switch_node(net, parts): // connects Switching IC SW/LX + Inductor + Diode/FET
      ni.role = SwitchNode; ni.priority_tier = 1; ni.aggressor_class = 2; ni.pref_width_nm = max(500_000, ni.min_width_nm)
    else if is_rf_or_antenna(net, parts, board):
      ni.role = RfProtected; ni.protect_existing = true; ni.target_impedance_ohm = Some(50.0)
    else if is_analog_sensitive(net, parts, schematic):
      ni.role = AnalogSensitive; ni.priority_tier = 3; ni.victim_guard_mask = 1 | 2 // guard from Clock & SwitchNode
    else if net in buses:
      ni.role = HighSpeedBus; ni.priority_tier = 3; ni.bus_group = Some(bus_id)
      ni.forbid_plane_split = (bus.is_ddr_or_fast)
    else if is_reset_or_strap(net):
      ni.role = ResetStrap; ni.priority_tier = 5

    apply_dru_hard_constraints(&mut ni, base) // .kicad_dru always wins on min/max bounds
    apply_user_overrides(&mut ni, overrides)  // explicit user edits always win
  return DesignIntent
```

#### Algorithm 2: BGA / Fine-Pitch Ordered Escape (`plan_bga_escape`)
- **Complexity:** $O(V_{\text{bga}} \cdot E_{\text{bga}} \log V_{\text{bga}})$ via successive shortest augmenting paths on each BGA grid (< 20 ms for a 400-ball FPGA).
- **Invariant:** Every emitted dogbone, via, and breakout segment satisfies `Spec::sizes_at(net, layer, pt)` and never overlaps another net's pad or via.

```text
function plan_bga_escape(board, intent, spec) -> EscapePlan:
  for each fp in board.footprints where is_bga(fp):
    grid = extract_ball_grid(fp) // pitch_x, pitch_y, rows, cols
    region_rules = spec.sizes_at_footprint(fp) // reads .kicad_dru underFPGA via/clr!
    // Step 1: Quadrant dogbone fanout for Power/GND balls straight to plane layers
    for each ball in grid where ball.net.role in {Ground, Power}:
      dir = quadrant_diagonal(ball, grid.center) // (+1,+1), (-1,+1), etc.
      via_pt = ball.center + dir * (pitch / 2)
      if region_rules.via_fits(ball.net, via_pt) or region_rules.allow_via_in_pad:
        emit_plane_drop(ball, via_pt)

    // Step 2: Outer 1-2 signal rings escape on surface layer without vias
    surface_escaped = escape_outer_rings_on_surface(grid, region_rules)

    // Step 3: Remaining inner signal balls -> Min-Cost Max-Flow across signal layers
    // Graph nodes: (r, c, layer) for each signal layer; edges to 4-neighbors (capacity = tracks_per_channel)
    // Source -> each unescaped ball (cap 1, diff-pair balls coupled to adjacent channel pair)
    // Perimeter ring nodes -> Sink (cap 1, cost = Manhattan distance to ball's destination bbox center)
    flow = min_cost_max_flow(bga_channel_graph)
    for each ball_path in decompose_flow_paths(flow):
      emit_via_and_escape_track(ball_path, region_rules)
      register_virtual_terminal(ball_path.net, ball_path.perimeter_exit_pt, ball_path.layer)
```

#### Algorithm 3: 3D PathFinder Global Router (`global_route_pathfinder`)
- **Complexity:** $O(I \cdot |S_{\text{sub}}| \cdot N_{\text{bbox}} \log N_{\text{bbox}})$ where $I \le 40$ iterations and coarse gcell count $N_{\text{bbox}}$ is typically 50 to 2,000. Total runtime `< 0.1 s` on 2L boards, `0.5–3.0 s` on 4L–12L boards.
- **Cost Constants (Initial Tuned Values):**
  - `W_PREF = 1.0`, `W_WRONG_WAY = 3.0`, `W_COURTYARD = 1.8`
  - `W_VIA_2L = 7.0`, `W_VIA_ML = 4.0`, `W_SILK_OR_HOLE = 6.0`
  - `W_PLANE_SPLIT_SOFT = 12.0`, `W_CROSSTALK = 8.0`
  - `P_FAC_0 = 0.5`, `P_MULT = 1.5` (capped at `P_MAX = 64.0`), `H_FAC = 0.8`
- **Tuning Protocol:** Only adjust constants if corpus regression shows > 1.25x designer vias (raise `W_VIA_*` by +20%) or > 5% wrong-way routing (raise `W_WRONG_WAY` to `3.5`). Never tune per board.

```text
function global_route_pathfinder(grid: &mut GlobalGrid, subnets: &[Subnet], budget) -> GlobalRoutes:
  // Order subnets deterministically by (priority_tier, bus_group, hpwl, canonical_id)
  ordered = sort_deterministic(subnets)
  routes = vec![None; ordered.len()]

  // Iteration 0: initial minimum-cost routes (all subnets)
  for iter in 0..40:
    if cancelled_or_expired(budget): break
    p_fac = min(64.0, 0.5 * 1.5_f32.powi(min(iter, 12)))
    overflow_total = 0

    for (idx, sub) in ordered.iter().enumerate():
      // After iter 0, only rip up subnets using at least one overflowed edge (fast!)
      if iter > 0 && !route_has_overflow(&routes[idx], grid): continue
      if let Some(old) = routes[idx].take():
        decrement_demand(grid, &old, sub.slot_demand)

      // 3D weighted A* on GlobalGrid (heuristic = h_scale * Manhattan + via_lb)
      // Bus groups route their ribbon width (k * slot_demand) along one shared corridor
      path = astar_3d_gcell(grid, sub.src, sub.dst, sub, p_fac)
      increment_demand(grid, &path, sub.slot_demand)
      routes[idx] = Some(path)

    // Update PathFinder history penalty h_t(e) on every overflowed edge
    for edge in grid.all_edges_mut():
      let ov = edge.demand.saturating_sub(edge.capacity);
      if ov > 0:
        edge.history += 0.8 * (ov as f32)
        overflow_total += ov

    if overflow_total == 0:
      break // Converged! Zero global congestion.

  return GlobalRoutes { routes, residual_overflow: overflow_total }
```

#### Algorithm 4: Corridor-Guided Detailed Router & Incremental `TileDeltaIndex` (`detailed_route_corridor`)
- **Complexity:** Search space bounded to corridor area $A_{\text{corr}} \approx L_{\text{net}} \cdot (3 \cdot G_{\text{cell}})$, reducing expansions by 15x–80x over whole-board 50 um A*. Incremental cache update is $O(|\Delta \text{tiles}|)$ (~2–15 tiles, `< 0.2 ms` per committed net).
- **Grid Resolution:** Adaptive two-tier pitch: `100 um` in normal open corridors, automatically dropping to `25 um` (or `min_track_pitch / 4`) inside fine-pitch/BGA tiles (`pitch <= 0.65 mm`).

```text
function detailed_route_corridor(board, intent, spec, global_routes, tile_idx, protect_mask, budget):
  checkpoint = RouteCheckpoint::from_board(board)
  for (subnet, gpath) in ordered_subnets_with_global_paths:
    if cancelled_or_expired(budget): return checkpoint
    // Expand corridor lazily: halo = 1 gcell -> 2 gcells -> full subnet bbox
    for halo in [1, 2, FULL_BBOX]:
      corridor = dilate_gcells(gpath, halo)
      tile_idx.ensure_tiles_fresh(corridor, board, spec) // incremental dirty-tile stamp only!

      // Region-accurate rule sizes evaluated per tile/point (fixes dead Spec::sizes D2)
      let res = if subnet.is_diff_pair():
        route_diff_pair_corridor(corridor, subnet, tile_idx, spec, board)
      else:
        route_single_corridor(corridor, subnet, tile_idx, spec, board)

      if let Ok(raw_poly) = res:
        // Legalize exact KiCad geometry via ported PNS LinePlacer / DiffPairPlacer
        if let Ok(legal_items) = pns_legalize_and_shove(board, raw_poly, subnet, protect_mask):
          if !crosses_same_net(&legal_items, board) && local_drc_clean(&legal_items, board):
            commit_items(board, &legal_items)
            tile_idx.mark_dirty_bbox(bbox_of(&legal_items))
            break

    if subnet_still_unrouted:
      // Bounded local rip-up (max 4 unlocked blockers, never ProtectMask)
      blockers = find_min_unlocked_blockers(corridor, subnet, protect_mask, max=4)
      if try_local_rip_and_swap(board, subnet, blockers, tile_idx, spec):
        continue
      else:
        record_failure_diagnostic(subnet, blockers, corridor, spec)

  // Periodically snapshot verified DRC-clean anytime checkpoint
  checkpoint.update_if_better_and_clean(board)
```

#### Algorithm 5: First-Class Differential Pair & Via-Pair Router (`route_diff_pair_corridor`)
- **State Space:** `(x, y, layer_idx, octant_dir)` representing the **centerline** of the coupled pair.
- **Clearance Check:** At each step, verify two parallel track footprints offset $\pm \frac{w(l) + g(l)}{2}$ perpendicular to `octant_dir` against `TileDeltaIndex`, using layer- and region-specific `w(l), g(l)` from `Spec::sizes_at`.
- **Via-Pair Transition:** Transition from layer $l_1 \to l_2$ requires placing two vias at $\pm \frac{d_{\text{pair}}}{2}$ perpendicular (or $\pm 45^\circ$ staggered) to `octant_dir`, both DRC-clean and avoiding plane splits; if `l_1` and `l_2` reference different ground planes, reserve 1 adjacent GND return via site within `2.0 * via_pitch`.
- **Pad Breakout/Entry:** Within `<= max_uncoupled_nm / 2` of source and sink pads, run symmetric 2-terminal pad-to-coupled-point micro-search, minimizing initial length mismatch before entering the coupled centerline. Legalize final pair through `crates/engine/src/router/pns_diff_pair_placer.rs`.

#### Algorithm 6: Incremental Length/Skew Closure & DFM Optimizer (`close_lengths_and_dfm`)
1. **Intra-pair skew:** Measure `delta_l = len(P) - len(N)` (plus `pad_to_die` delta). Select the straight coupled segment closest to the skew source with open lateral slack in `TileDeltaIndex`. Call `MeanderSkewPlacer` (`pns_meander_skew_placer.rs`) with target `|delta_l|`; validate immediately against `RTree` + local DRC before committing.
2. **Inter-net length / delay matching:** For each `delay_group` (e.g., `DDR_Byte0`), set `target = clamp(max_net_len, rule_min, rule_max)`. For each short net, pick highest-slack straight H/V segment away from pads/vias and invoke `MeanderPlacer` (`pns_meander_placer.rs`) in binary-searched amplitude steps (without cloning the whole `Board`, operating on a tiny local `PnsNode` slice, fixing D8). Verify length + DRC + zone continuity before committing (fixing D3).
3. **DFM 5-Pass Optimizer:** Execute Passes O1–O5 (Sec 4.9), checking each single-net modification via incremental `DrcEngine` check on the net's dirty bbox.

### 5.3 Exact Reuse Map for Kelvin's Ported KiCad 10 PNS Router (`crates/engine/src/router/`)

Kelvin already owns a complete, high-fidelity Rust port of KiCad 10.0.8 PNS. Reuse it strictly through these entry points and patch these exact limits:

| KiCad PNS Module (`crates/engine/src/router/`) | Exact Entry Point Reused | Role in New Autorouter | Known Limit & Required Patch |
| --- | --- | --- | --- |
| `router_tool.rs` & `pns_kicad_iface/commit.rs` (`RouterTool`, `KicadIface`) | `RouterTool::new`, `committed`, `sync_world`, `commit_routing` | Bridges `Board` <-> `PnsNode` and enforces `MK_LOCKED` on `ProtectMask` | **Patch D13 (`commit.rs:107`):** update `Overlay` incrementally even when custom `.kicad_dru` rules exist instead of triggering 190 ms/conn full board rebuild; preserve `ProtectMask` lock bits |
| `router_tool/field.rs` (`FieldProbe`) | Replace `FieldProbe::Via` obstacle query | Exact clearance & shape lookup | **Patch D4:** stop constructing 1.6 mm dummy via and querying `layers().start()` only; pass actual layer + actual `ViaSize`/`TrackWidth` from `Spec::sizes_at` |
| `pns_line_placer.rs` (`LinePlacer`) | `LinePlacer::start`, `move_to`, `fix_route` | Detailed single-net segment legalization, walkaround, gentle shove of unlocked nets | **Patch D10:** enable same-net segment intersection check for non-endpoint crossings |
| `pns_diff_pair_placer.rs` (`DiffPairPlacer`) | `DiffPairPlacer::start`, `move_to`, `fix_route` | Coupled diff-pair legalization & pad breakout | Ensure layer-specific width/gap updates on via-pair layer transitions |
| `pns_shove.rs` (`Shove`) | `Shove::shove_lines` (called via `LinePlacer`) | Local push-aside of unlocked autorouted tracks (never `ProtectMask`) | Cap recursion depth (`MAX_SHOVE_DEPTH = 4`) so shove never ripples across whole board |
| `pns_optimizer.rs` & `pns_optimizer_dp.rs` | `Optimizer::optimize`, `DpOptimizer::optimize` | Pass O1 straightening, obtuse corner merge, smart pad entry | Add H/V collinearity preference and acid-trap angle guard (`>= 89°`) |
| `pns_meander_placer.rs`, `pns_dp_meander_placer.rs`, `pns_meander_skew_placer.rs` | `MeanderPlacer::move_to`, `MeanderSkewPlacer::move_to` | Stage 6 intra-pair skew & inter-net length/delay closure | Drive from lightweight local `PnsNode` instead of cloning whole `Board` (fixes D8) |
| `pcbnew_rule_resolver.rs` & `board_rules.rs` | `PcbnewRuleResolver::clearance`, `BoardRules` | Exact KiCad `.kicad_dru` rule evaluation | Wire directly into `Spec::sizes_at` for region-specific track/via/clearance lookups (fixes D2) |

---

## 6. What Happens to Today's Code (File-by-File Disposition)

Every file from the brief audited under `/Users/hridyaagrawal/Honey/kelvin-wt/audit/`:

| File | Action | Reason & Specific Change |
| --- | :---: | --- |
| `crates/engine/src/core/pcb_route_auto.rs` | **Replace** | Replace sequential loop with 8-stage pipeline orchestration, `ProtectMask`, anytime `RouteCheckpoint`, canonical commit (fixes D3, D7, D11). |
| `crates/engine/src/core/pcb_route_auto_job.rs` | **Change** | Add stage progress reporting, live checkpoint publication, `time_budget_s`, and `< 200 ms` cancel propagation. |
| `crates/engine/src/core/pcb_autoroute.rs` | **Change** | Extend `AutorouteParams` with `preset`, `time_budget_s`, `intent_overrides`, `keep_nets`, `keep_regions`, `allow_modify_existing`, `scope`, and return `IntentSummary` + `PlacementAdvice`. |
| `crates/engine/src/core/pcb_route_intent.rs` *(new)* | **Create** | Full Intent Engine (Sec 4.2, Alg 1) reusing `ax/review/{rails,parts,power,signals,layout}` + `pcb/impedance.rs` + `calc/*`. |
| `crates/engine/src/core/pcb_route_planes.rs` *(new)* | **Create** | `PlaneMap`, direct pad-to-plane via drops, return-path split field, decoupling loop planner, multi-via power transitions (Sec 4.4). |
| `crates/engine/src/core/pcb_route_escape.rs` *(new)* | **Create** | True BGA/QFN detector + min-cost max-flow ordered escape with region-specific `.kicad_dru` rules (Sec 4.5, Alg 2). |
| `crates/engine/src/core/pcb_route_global/{mod,grid,capacity,flute,pathfinder,advice}.rs` *(new)* | **Create** | Split across 3 single-lane steps (`S6a` grid/capacity, `S6b` FLUTE + 3D PathFinder, `S6c` Placement Advice; Sec 4.6 & 10.4). |
| `crates/engine/src/core/pcb_route_fast_emit.rs` & `pcb_route_ripup.rs` *(new)* | **Create** | Direct-emission fast path (`< 0.3 ms/conn`, Sec 10.5, `S7a`) and bounded local rip-up (`<= 4` unlocked blockers, `S7b`). |
| `crates/engine/src/core/pcb_route_dfm.rs` *(new)* | **Create** | 5-pass post-route DFM & geometry optimizer (H/V straighten, via cleanup, acid-trap fix, margin push, anti-tombstoning, silkscreen avoidance) (Sec 4.9). |
| `crates/engine/src/core/pcb_route_field.rs` | **Refactor** | Convert from whole-board 50 um A* to corridor-restricted adaptive multi-res detailed search with `job.cancelled()` polling every 2,048 pops (fixes D5), region-aware sizes (fixes D2), and anti-self-cross (fixes D10). |
| `crates/engine/src/core/pcb_route_field/store.rs` | **Replace** | Replace whole-cache `WorldStamp` invalidation with incremental dirty-bbox `TileDeltaIndex` (fixes D6). |
| `crates/engine/src/core/pcb_route_field/*` (other submodules) | **Change** | Adapt grid coordinates & cost terms to corridor bounds, plane-split penalty, silkscreen/hole penalty, and adaptive 100/25 um tiles. |
| `crates/engine/src/core/pcb_route_spec.rs` & `pcb_route_spec/*` | **Keep & Wire** | Parser and rule model are solid; wire dead `Spec::sizes`, `Spec::allows_track`, `Spec::allows_via` into escape, global, and detailed routers (fixes D2). |
| `crates/engine/src/core/pcb_route_couple.rs`, `pcb_route_pair.rs`, `pcb_route_pairs.rs` | **Refactor** | Upgrade to first-class coupled centerline + symmetric via-pair router; expand pair detection from schematic + board; move `match_lengths` inside DRC verification loop (fixes D3). |
| `crates/engine/src/core/pcb_route_tune.rs` & `pcb_route_tune/*` | **Refactor** | Eliminate per-attempt full `Board` clone + `DrcEngine` rebuild (fixes D8); drive `MeanderPlacer` / `MeanderSkewPlacer` on local `PnsNode` with `pad_to_die` delay support. |
| `crates/engine/src/core/pcb_route_limits.rs` | **Change** | Fix dead `Limit::no_pair` infinite loop (fixes D1); unify retry/remedy limits with PathFinder & bounded local rip-up. |
| `crates/engine/src/core/pcb_route_verify.rs` | **Refactor** | Replace full-refill prefix bisection and `format!("{own:?}")` map keys (fixes D9) with direct DRC-UUID offending-net localization + incremental zone checks. |
| `crates/engine/src/core/pcb_route_close.rs` | **Delete / Merge** | Absorbed cleanly into `pcb_route_tune.rs` inside the unified verified closure stage. |
| `crates/engine/src/core/pcb_route_explain.rs` & `pcb_route_why.rs` | **Change** | Upgrade output to structured `FailureDiagnostic` (blocker, bottleneck um, required um, fix) + `PlacementAdvice` (fixes silent omissions like `j2`). |
| `crates/engine/src/core/pcb_route.rs`, `pcb_route_connect.rs`, `pcb_unroute.rs`, `pcb_repair.rs`, `route_loans.rs`, `route_steps.rs` | **Keep** | Interactive routing, unrouting, local repair helpers, and UI loan machinery remain valid; wire `pcb_repair.rs` into incremental footprint-move repair (R21). |
| `crates/engine/src/router/router_tool/field.rs`, `pns_kicad_iface/commit.rs`, `pns_node/query.rs` | **Change** | Fix `FieldProbe::Via` dummy drill & start-layer bug (D4); fix `committed()` full rebuild on `.kicad_dru` boards (D13); add same-net non-endpoint crossing guard (D10). |
| `crates/engine/src/core/route_*_tests.rs` | **Keep & Expand** | Keep bug-pinning tests; add regression tests for D1–D12 and R1–R35 per `AGENTS.md` Verification bar. |
| `xtask/src/route_bench.rs` & `xtask/src/router.rs` | **Refactor** | Replace 8-net non-zoned `pick_nets` bias with full T1–T5 whole-board + partial + nudge + Freerouting head-to-head benchmark suite (Sec 3). |
| `crates/app/src/shell/tools/route/autoroute.rs`, `autoroute_card.rs`, `route/loan.rs` | **Change** | Add whole-board button (no selection needed), pre-run Intent review table, preset/time budget, live anytime progress + Stop, per-net/region Keep & Reroute Rest, failure & placement advice list (fixes D12). |
| `crates/engine/src/ax/*` & `crates/ax/src/do_tool.rs` | **Change** | Expose `board.autoroute_intent` (inspect/preview without routing) and upgraded `board.autoroute` schema with full structured return (`intent`, `routed`, `failed`, `placement_advice`, `metrics`, `keep_token`). |

---

## 7. User-Facing Contract (App UI + Agent `board.autoroute`)

### 7.1 Zero-Setup Plain Controls & Three-Phase Workflow

#### Phase 1: Before Run (Inspect Intent & Choose Scope)
- **One-click default (zero setup):** Opening the Autoroute panel (or calling `board.autoroute {}`) works immediately on the **Whole Board** with preset **`Balanced`**, `protect_existing: true`, and `time_budget_s: 60`. No selection required; no cryptic cost knobs shown.
- **Plain Controls:**
  - **Scope:** `Whole Board` | `Unrouted Only` | `Selected Items / Nets` | `Net Class` | `Draw Area`
  - **Quality Preset:** `Fast` (15 s budget, 10 PathFinder iters, basic optimize) | `Balanced` (60 s, 25 iters, full DFM optimize) | `Thorough` (180 s, 40 iters, extended rip-up + DFM)
  - **Existing Copper:** `Keep Untouched (Default)` | `Allow Shove` | `Reroute Selected Scope`
  - **Checkboxes:** `Match diff pairs & lengths` (on by default when detected) | `BGA/QFN auto-fanout` (on by default when BGA detected) | `Allow via-in-pad` (off unless board rule enables it).
- **Pre-Run "What the Router Understood" Table (`IntentSummary`):**
  Displays grouped counts and expandable rows *before* clicking Start (and via `board.autoroute_intent {}` for agents):
  - Columns: `Net / Group`, `Inferred Role`, `Width / Clearance`, `Target / Rules` (e.g., `90 ohm diff, <= 0.15 mm skew`, `3.3V power, 0.5 mm, 2 vias`, `No plane split`), `Evidence` (e.g., `USB D+/D- on U1 + schematic bus`), `Confidence` badge (`High` / `Medium` / `Rule`).
  - User can click any row to change its role, width, or mark `Protect` / `Skip` before starting. Agents pass `intent_overrides: [{ net, role?, min_width_mm?, max_skew_mm?, protect? }]`.

#### Phase 2: During Run (Live Anytime Preview & Instant Stop)
- Live progress bar showing current stage (`1/7 Analyzing Intent`, `2/7 Power & Planes`, `3/7 BGA Escape`, `4/7 Global Plan`, `5/7 Routing 84/124`, `6/7 Length & Skew`, `7/7 DFM Polish`), elapsed vs budget, routed count, and via count.
- **Live Canvas Preview:** Updates smoothly whenever a new DRC-clean checkpoint completes (throttled to <= 4 Hz).
- **Instant Stop Button:** Cancels within `<= 200 ms` and offers **Keep Best Clean Result (`84/124 routed, 0 DRC`)** or **Discard**, never leaving broken copper or corrupted vias.

#### Phase 3: After Run (Selective Acceptance, Diagnostics & Steering)
- **Summary Header:** `122 / 124 connected · 0 DRC errors · 82 vias · 14.2 s` with one-click **Accept All** or **Discard**.
- **Per-Net & Per-Region Keep / Reroute (No Manual Locking):**
  - Click any net in the result list or drag a box on the canvas to mark **Keep** (locks it into `ProtectMask` for the next pass) or **Reroute This** (rips only that net/region and re-runs locally).
- **Per-Connection Failure List (Always Explicit, Never Silent):**
  Each unrouted connection displays:
  - `Net` & `From -> To` pads (clicking pans/zooms canvas directly to the bottleneck).
  - `Why`: plain-English root cause naming the exact blocker and exact dimensions, e.g.:
    `Blocked between U3.14 (VCC) and C12.1 on F.Cu: available gap 112 um, need 180 um (track 150 + clr 150).`
  - `Fix`: actionable one-liner (`Shift C12 +0.3 mm right`, `Enable 0.12 mm neck-down under U3`, or `Allow routing through existing U3.14`).
- **Placement Advice Panel:** Lists up to 5 concrete footprint rotation/shift recommendations when congestion overflow or crossing spikes were detected.
- **Steering Primitives (UI + AX):**
  - `guides`: user-drawn corridor polyline for a net or bus (`steer_guides: [{ net_or_group, layer?, points }]`) that biases PathFinder gcells along the guide (`0.3x` cost).
  - `keepouts`: temporary or board keep-out polygons (`layer`, `no_tracks`, `no_vias`).
  - `layer_bias`: per-layer `Horizontal | Vertical | Any | PlaneOnly | NoRoute`.
  - `protect` / `reroute`: exact net list, footprint list, or bounding box.

### 7.2 Agent Tool Schema (Superseded by 5-Verb Async Job Protocol in Section 10.7)

```jsonc
// 1. Preview intent without mutating copper
kelvin.apply("board.autoroute_intent", { scope: "board" })
// -> { stackup_layers, plane_layers, bgas, intents: [NetIntent...], warnings: [...] }

// 2. Run router (zero-arg default works out of the box)
kelvin.apply("board.autoroute", {
  scope: "board" | { nets: [...] } | { net_classes: [...] } | { region_mm: [x1,y1,x2,y2] } | { moved_footprints: [...] },
  preset: "fast" | "balanced" | "thorough",
  time_budget_s: 60,
  protect_existing: true,
  keep_nets: ["..."],
  keep_regions_mm: [[x1,y1,x2,y2]],
  intent_overrides: [{ net: "VIN", min_width_mm: 0.8, min_vias_per_jump: 2 }],
  steer_guides: [{ group: "DDR_BYTE0", layer: "In2.Cu", points_mm: [[x,y], ...] }],
  layer_bias: { "F.Cu": "horizontal", "B.Cu": "vertical", "In1.Cu": "plane_only" },
  dry_run: false
})
// -> {
//   status: "complete" | "partial" | "time_budget" | "cancelled",
//   routed: 124, total: 124, drc_errors: 0, vias_added: 82, length_mm: 618.4,
//   elapsed_s: 14.2, hv_share: 0.74, plane_splits: 0,
//   intent_summary: [...],
//   pairs: [{ pos, neg, skew_mm, coupled_share, met }],
//   failed: [FailureDiagnostic...],
//   placement_advice: [PlacementAdvice...],
//   metrics: { global_s, escape_s, detail_s, tune_s, dfm_s, verify_s, peak_ram_mb }
// }
```

---

## 8. Build Plan (Sonnet-Ready, Ordered Steps, Staged Cuts & Risk Register)

Every step follows `AGENTS.md` Verification rules: write the proving test *first* (observing the exact failure on baseline before the fix), tag each proving test with its exact verification kind (`[pins bug]`, `[hand-computed / property check]`, `[contract guard]`, or `[corpus gate]`), then implement and verify zero regressions on earlier tiers.

### Defect Disposition Table (D1–D13: Fixed in S1 vs Deferred)

| Defect | Location (`98a8c364c`) | Summary | Fixed In | Why S1 or Why Deferred |
| :-: | --- | --- | :-: | --- |
| **D1** | `pcb_route_limits.rs:24,168` | Dead `Limit::no_pair` infinite loop risk | **S1** | Local soundness fix (< 40 LOC) |
| **D2** | `pcb_route_spec.rs:484,513,535` | Dead `Spec::sizes`/`allows_track`/`allows_via` ignoring `.kicad_dru` area rules | **S1** | Unblocks `vme-wren` 400 um BGA vias immediately |
| **D3** | `pcb_route_auto.rs:694` | `match_lengths` mutates copper after DRC verify | **S1** | Move inside verify loop; immediate soundness fix |
| **D4** | `router/router_tool/field.rs:61-73` | `FieldProbe::Via` 1.6 mm dummy drill + start-layer only | **S1** | Small isolated fix in `router_tool/field.rs` |
| **D5** | `pcb_route_field.rs:402,552` | No `job.cancelled()` inside `search_at`/`widest` | **S1** | Poll every 2,048 pops (< 20 LOC) |
| **D6** | `pcb_route_field/store.rs:21-36` | Whole 256 MB tile cache invalidated per net | **S3** | Requires new dirty-bbox `TileDeltaIndex` |
| **D7** | `pcb_route_auto.rs` (`Plan::read`) | Drops `ItemRef::Zone` endpoints from ratsnest | **S5** | Requires `PlaneMap` and direct via-to-plane drops |
| **D8** | `pcb_route_tune.rs` | Clones whole `Board` + rebuilds DRC per meander attempt | **S8** | Replaced alongside local `PnsNode` meander rewrite |
| **D9** | `pcb_route_verify.rs:264` | Heavy full-refill prefix bisection & stringly keys | **S3** | Replaced by direct DRC-UUID offending-net localization |
| **D10** | `pns_node/query.rs` & `pcb_route_field.rs` | Same-net self-crossing allowed | **S1** | Local non-endpoint crossing guard |
| **D11** | `pcb_route_auto.rs` | Random UUIDs / non-canonical commit ordering (209 diff lines) | **S1** | Canonical sort + deterministic seeded UUIDs |
| **D12** | `crates/app/.../autoroute{,_card}.rs` | Missing whole-board UI, Intent preview, Stop/Keep controls | **S11a/b** | Built once Intent (S4) and Job API (S10) exist |
| **D13** | `router/pns_kicad_iface/commit.rs:107` | `committed()` returns `false` on any `.kicad_dru` board -> 190 ms/conn full board rebuild | **S1** | Critical scale blocker measured in Review Round 1 (Sec 10.5) |

### Step-by-Step Plan (Single-Lane Steps `<= 1,500` LOC, Staged Releases A -> B -> C)

| Step | Stage | Size | Files to Touch | Implements | Proving Test (Must Fail First; AGENTS.md Kind) | Benchmark Gate / Non-Regression |
| :-: | :-: | :-: | --- | --- | --- | --- |
| **S1** | **A** | **M** | `pcb_route_limits.rs`, `pcb_route_field.rs`, `router/router_tool/field.rs`, `router/pns_kicad_iface/commit.rs`, `pcb_route_auto.rs`, `pns_node/query.rs` | Fix defects **D1, D2, D3, D4, D5, D10, D11, D13** (including incremental `.kicad_dru` `Overlay` in `commit.rs`). | `[pins bug]` 8 pinned regressions: `sonde` byte-identical rerun (209 diffs today); `vme-wren` uses 400 um BGA via & `< 5 ms/conn` commit (191 ms today); cancel `<= 200 ms`; `StickHub` 0 self-crossings. | `vme-wren` DDR4 `1/9 -> >= 6/9`; `jetson` 12-net `<= 2 s`; 0 regressions on `ecc83`/`sonde`. |
| **S2** | **A** | **M** | `xtask/src/route_bench.rs`, `xtask/src/router.rs`, `xtask/fixtures/router/*` | Full T1–T5 corpus + synthetic benchmark harness, Freerouting v2.6.0 head-to-head runner, quality scorer (`clean_corridor_score`, bend cap, detour, DFM margin, plane splits, determinism). | `[contract guard]` Harness runs on `98a8c364c` and reproduces exact baseline table from `router-evidence.md`. | Automated gate for every subsequent step S3–S15. |
| **S3** | **A** | **M** | `pcb_route_field/store.rs`, `pcb_route_field.rs`, `pcb_route_verify.rs` | Incremental dirty-bbox `TileDeltaIndex` (**D6**) + direct DRC-UUID localization (**D9**) + anytime `RouteCheckpoint`. | `[pins bug]` `StickHub` tile-stamping drops `44.7 s -> <= 3.0 s`; `vme-wren` 9-net stamping `16.8 s -> <= 1.5 s`; `[contract guard]` mid-run cancel returns 0-DRC checkpoint. | **Stage A (`v0.3`) Cut Line:** `StickHub` >= 3x faster (`<= 20 s`), 0 completion/DRC regression. |
| **S4** | **B** | **M** | `pcb_route_intent.rs` *(new)*, `pcb_autoroute.rs`, `crates/engine/src/ax/*`, `xtask/fixtures/router/intent_labels/*.toml` | **Intent Engine** (Sec 4.2, Alg 1, Sec 10.2) with damage-ordered hard thresholds, `intent_overrides`, and `board.autoroute.intent`. | `[corpus gate]` `>= 95%` P/R strictly on the 6 held-out labeled boards (Sec 10.2); `[contract guard]` explicit `.kicad_dru` & user overrides always win; HV `0.60–0.89` emits blocking warning. | 0 false-positive BGA/HV hard locks; `< 250 ms` intent latency even on 12L `vme-wren`. |
| **S5** | **B** | **M** | `pcb_route_planes.rs` *(new)*, `pcb_route_auto.rs` | **Plane, Return-Path & Power Planner** (Sec 4.4, **D7**): live filled zones, direct pad-to-plane via drops, `ref_plane_net` split map, pin-first decaps, IPC-2152 widths, parallel vias. | `[pins bug]` `sonde` & `StickHub` with zones intact have 0 unconnected GND-to-zone pads (2–26 DRC errs today); `[hand-computed / property check]` `synth_hv_creepage` 0 IEC 60664 errs. | `sonde xilinx` 100% (48/48, 0 DRC); `pic_programmer` >= 98%; `One-Air-Max` GND pads drop to planes cleanly. |
| **S9** | **B** | **M** | `pcb_route_dfm.rs` *(new)*, `pcb_route_auto.rs` | **5-Pass Post-Route DFM & Geometry Optimizer** (Sec 4.9): courtyard-diagonal cleanup, redundant via removal, acid-trap fix, DFM margin push, anti-tombstoning, silkscreen avoidance. | `[hand-computed / property check]` 0 acute `< 89°` acid traps & 0 unintended via-in-pad; `[corpus gate]` `pic_programmer`/`sonde` clean corridor + bend cap `<= 1.25x` + 0 new `starved_thermal`/tombstoning. | Visual `--snap` inspection on `pic_programmer` & `sonde` passes keepability bar; 0 DRC regressions. |
| **S10** | **B** | **M** | `pcb_repair.rs`, `pcb_route_auto.rs`, `pcb_route_explain.rs`, `pcb_route_why.rs` | **Incremental Trust & Local Repair**: `ProtectMask`, `KeepMask`, moved-footprint repair via `zone.fill_dirty` + `drc.local`, structured `FailureDiagnostic`. | `[contract guard]` Kept/existing tracks byte-identical (SHA-256); every failure includes blocker + gap_um + fix; `[corpus gate]` 2L nudge repair `<= 2 s`, `>= 95%` untouched. | Passes R20, R21, R24, R25, R35; 0 silent omissions. |
| **S11a** | **B** | **M** | `crates/app/src/shell/tools/route/autoroute{,_card}.rs`, `crates/ax/src/do_tool.rs`, `crates/cli/src/session.rs` | **Stage B App UI & Agent Job API** (Sec 7, Sec 10.7, **D12**): whole-board button, Intent review/edit table, presets, live preview + Stop, Keep/Reroute, 5-verb async job API within byte caps. | `[contract guard]` Exact byte-budget & schema tests for `intent`/`start`/`status`/`cancel`/`accept` on `pic_programmer`; interactive `--snap` check per `docs/design-bar.md`. | **Stage B (`v0.4`) Cut Line:** T1 100% keepable `<= 5 s`; clean Intent/Trust/Job workflow shipped. |
| **S6a** | **C** | **M** | `core/pcb_route_global/{mod,grid,capacity}.rs` *(new)* | 3D `GlobalGrid`, static obstacle capacity subtraction, `PlaneMap` split flags, frozen `GlobalCorridor` contract (parallel with `S7c`). | `[hand-computed / property check]` Synthetic edge capacity exact; `[corpus gate]` designer copper on `StickHub`/`One-Air-Max`/`CM5` fits `<= 1.05x` edge capacity on `>= 98%` of edges. | Build `< 50 ms`, RAM `< 4 MB`. |
| **S7c** | **C** | **M** | `core/pcb_route_escape.rs` *(new)* | True BGA/QFN detector + region-aware `.kicad_dru` fanout + min-cost max-flow ordered escape (parallel with `S6a`). | `[pins bug]` SO-8 PowerPAD never triggers BGA escape; `[corpus gate]` `vme-wren` DDR4 Byte0 escapes 9/9; `jetson` 32-net BGA escapes cleanly. | 0 BGA-channel chokes; `vme-wren` Byte0 9/9 `<= 15 s`. |
| **S6b** | **C** | **M** | `core/pcb_route_global/{flute,pathfinder}.rs` *(new)* | FLUTE degree 2–9 RSMT + Prim-Dijkstra + 3D PathFinder negotiated congestion, plane-split ban, bus ribbons, steering-guide bias (parallel with `S7a`). | `[corpus gate]` PathFinder converges to `overflow == 0` in `<= 2 s` on `One-Air-Max` & `CM5`, `<= 3 s` on `RoyalBlue54L`, 0 HS plane splits. | Global routing `< 3 s` across T1–T4. |
| **S7a** | **C** | **M** | `core/pcb_route_fast_emit.rs` *(new)*, `core/pcb_route_field.rs` | Corridor-restricted multi-res search + **Direct-Emission Fast Path** (`< 0.3 ms/conn`, invoking `LinePlacer`/`Shove` only on conflicts) + `ProtectMask` (parallel with `S6b`). | `[corpus gate]` `One-Air-Max` & `CM5` finish whole-board `<= 60 s`; `vme-wren` 15-net legalizes `< 1.0 ms/conn`; `[contract guard]` `ProtectMask` untouched. | Eliminates 470–668 s legalization cliff (Sec 10.5). |
| **S6c** | **C** | **S** | `core/pcb_route_global/advice.rs` *(new)*, `core/pcb_route_explain.rs` | Placement Advice Engine (virtual 90°/180°/270° rotations & shifts on congested unlocked footprints; parallel with `S7b` & `S8`). | `[hand-computed / property check]` `synth_flipped_ic` recommends rotating flipped IC 180° with `>= 50%` crossing drop in `< 100 ms`. | Emits top-5 actionable advice items within byte budget. |
| **S7b** | **C** | **M** | `core/pcb_route_ripup.rs` *(new)*, `pcb_route_limits.rs`, `pcb_route_auto.rs` | Bounded local rip-up (`<= 4` unlocked blockers), negotiated retry, full pipeline wiring of `S6b`+`S7a`+`S7c` (parallel with `S6c` & `S8`). | `[corpus gate]` `StickHub`/`mixer` `>= 98%`, `One-Air-Max` `>= 97%` (`<= 45 s`), `CM5` `>= 96%` (`<= 60 s`), `RoyalBlue54L` `>= 95%` (`<= 45 s`), 0 DRC. | Meets all T1–T4 completion & time targets. |
| **S8** | **C** | **M** | `pcb_route_couple.rs`, `pcb_route_pair.rs`, `pcb_route_tune.rs`, `pcb_route_close.rs` *(delete)* | First-class coupled diff pairs + symmetric via pairs (Alg 5) + local-`PnsNode` incremental length/skew closure (**D8**, Alg 6, `pad_to_die`, verified inside loop; parallel with `S6c` & `S7b`). | `[pins bug]` `StickHub` all 8 USB pairs `<= 0.15 mm` skew & `>= 80%` coupled (8.85 mm / 46% today); `[corpus gate]` `vme-wren` DDR4 Byte0 9/9 length-clean & 0 DRC. | Tuning `< 3 s` on `StickHub` & `vme-wren`; 0 post-tune DRC regressions. |
| **S11b** | **C** | **S** | `crates/app/src/shell/tools/route/autoroute{,_card}.rs` | Steering-guide drawing tool, layer-bias selector, Placement Advice jump-to-part UI, plus **Blind Human Keepability Gate** & **Freerouting v2.6.0 Head-to-Head**. | `[contract guard]` Guide bias alters PathFinder corridor; `[corpus gate]` all T1–T5 + Freerouting v2.6 win + Blind Human Gate (Sec 10.1) green. | **Stage C (`v1.0`) Cut Line:** full multi-layer & high-speed release. |

---

### ======== v1.0 FULL RELEASE CUT LINE (Staged A -> B -> C; see Sec 10.3) ========

**What a user gets across the three stages (all before v2):**
- **Stage A (`v0.3`, after S3):** Correct, deterministic, instant-cancel (`<= 200 ms`) native Rust router with `.kicad_dru` area rules fixed (`D1–D5, D10, D11, D13`) and 3x–10x speedup from incremental tile caching (`D6`).
- **Stage B (`v0.4`, after S11a):** Full schematic+board **Intent Engine**, live filled zones (`PlaneMap`), power-as-power & HV creepage, 5-pass DFM polish, non-destructive trust + Keep-and-Reroute + `<= 2 s` local nudge repair, App UI panel, and 5-verb Agent Job API: keepable **small/medium 2L whole boards** and **targeted partial routing on any board**.
- **Stage C (`v1.0`, after S11b):** Full 3D PathFinder global router, BGA/QFN ordered escape, corridor fast-emission detailed router, coupled diff pairs with via pairs & verified length/skew closure, and Placement Advice: whole-board 2L through 12L beating Freerouting v2.6.0 end-to-end with 0 KiCad DRC errors and passing the **Blind Human Keepability Gate**.

### Deferred to v2 (Post-Cut-Line Steps)

| Step | Size | Scope | Why Deferred Beyond v1 |
| :-: | :-: | --- | --- |
| **S12** | **L** | **Deterministic Parallel Detailed Routing** (ternary spatial partitioning, Sec 4.9, R31) | Single-thread corridor + fast-emit routing already meets v1 time targets (`<= 60 s`); parallel partitioning accelerates large 6L–12L boards 3x–6x to reach v2 (`<= 15–25 s`) while keeping byte-identical determinism. |
| **S13** | **M** | **Full River-Routed Parallel Bus Engine & Broadside Cross-Layer Shielding** (R9 v2, Ozdal & Wong bus compaction) | v1 bus ribbons + PathFinder handle standard parallel buses (`kit-dev`, `vme-wren` DDR4); full river compaction + cross-layer broadside shielding raises ultra-dense bus boards (`video`, full DDR4/5) to 100%. |
| **S14** | **M** | **Single-Layer Auto-Jumper Synthesis, CPW RF Ground-Via Fencing, Thermal Copper Widening & Rigid-Flex Stackup Zones** (R8 v2, R10 v2, R27 v2, R34 v2) | Specialized board classes that build cleanly atop v1's `GlobalGrid` and `IntentEngine` without changing core abstractions. |
| **S15** | **M** | **Interactive Placement Preview & Optional 2L Any-Angle Analog Topological Pass** | Allows one-click application of `PlacementAdvice` moves and smooth any-angle routing on dedicated 2L analog boards. |

---

### Four Biggest Risks & Experiments That Retire Each

1. **Risk 1: Corridor-to-PNS Legalization Mismatch on Tight Multi-Layer & Diff-Pair Channels.**
   - *Failure mode:* The corridor A* path fits on a 25/100 um grid, but KiCad's `LinePlacer`/`DiffPairPlacer` snaps corners differently or refuses tight pad breakouts, causing cascading rip-ups and low completion on `StickHub` or `vme-wren`.
   - *Retiring experiment (at end of S1/S3, before S7a):* Measure acceptance rate of corridor paths handed to `LinePlacer`/`DiffPairPlacer` on `StickHub` (all 8 USB pairs) and `vme-wren` (DDR4 Byte0) once `Spec::sizes` and `FieldProbe::Via` are fixed. With Direct-Emission Fast Path (`S7a`), `LinePlacer` is only called on conflict/breakout subsets; if conflict acceptance `< 90%`, emit gridless obstacle-offset waypoints directly to `PnsNode` and use `Shove`/`Optimizer` as legalizer.
2. **Risk 2: PathFinder Global-to-Detailed Capacity Mismatch on Irregular PCB Geometry.**
   - *Failure mode:* Unlike uniform VLSI metal tracks, PCB pads, varying trace widths (0.12 mm signal vs 1.0 mm power), and 45° routing make coarse gcell capacity estimates noisy, either under-estimating (false placement-advice alarms) or over-estimating (detailed router fails inside an "uncongested" gcell).
   - *Retiring experiment (closing gate of S6a, before S6b/S7a):* Run `GlobalGrid` capacity estimation on `StickHub`, `One-Air-Max`, and `CM5_MINIMA_3` against the designer originals; verify that designer copper fits within `<= 1.05x` estimated gcell capacity on `>= 98%` of edges and calibrate track-slot demand scaling (`ceil((w_net + clr) / pitch_nom)`) across mixed widths.
3. **Risk 3: Incremental Zone Refill Latency & Island Detection on Pour-Heavy Boards (`One-Air-Max` 37 zones, `RoyalBlue54L` 267 zones, `vme-wren` 128 zones).**
   - *Failure mode:* Cold full refill takes 6.3 s on `vme-wren` (and 355–494 ms on `One-Air-Max`/`RoyalBlue54L`); calling full refill inside the detailed loop kills runtime, while skipping refill risks late island cuts.
   - *Status & retiring experiment (partially retired in Round 1; completed in S5):* Measured `zone.fill_dirty` today already runs in **27–261 ms** on `One-Air-Max`, **131 ms** on `vme-wren`, and **413 ms** on `RoyalBlue54L` (Sec 10.6). S5 validates that `GlobalGrid` `crosses_plane_split` prevents `>= 95%` of island cuts before refill runs, so `zone.fill_dirty` only needs to run at checkpoint/commit boundaries.
4. **Risk 4 (Added in Review Round 1): Legalization Cost at Scale on `.kicad_dru` & 3,000+ Connection Boards.**
   - *Failure mode:* Measured today at **168–201 ms per accepted connection** on `jetson-agx-thor` and `vme-wren` due to `D13` (`commit.rs:107` rebuilding the full board on every `.kicad_dru` commit -> 470–668 s whole-board), plus 5–15 ms/conn `LinePlacer` overhead even after D13 is fixed.
   - *Retiring experiment (at end of S1 & S7a):* In S1, patch `commit.rs:107` and measure `vme-wren` 15-net commit time dropping from `190.9 ms/conn` to `< 5 ms/conn`. In S7a, benchmark Direct-Emission Fast Path (`pcb_route_fast_emit.rs`) achieving `<= 0.5 ms/conn` average legalization across `One-Air-Max`, `CM5`, and `vme-wren` with 0 DRC regressions.
---

## 9. Open Questions for the Owner

Only genuine product/policy decisions that cannot be settled purely by engineering measurement:

1. **Deterministic UUIDs vs KiCad-Style Random UUIDs on Fresh Copper:**
   - *Choice:* To make `.kicad_pcb` output 100% byte-identical across repeated runs (R24), should newly routed tracks/vias use deterministic UUIDv5/BLAKE3-derived UUIDs (canonical, clean Git diffs, byte-identical reruns) or random UUIDv4s with canonical line sorting (copper & file order identical, only `(uuid ...)` tokens differ)?
   - *Recommendation:* **Deterministic UUIDs derived from board fingerprint + canonical geometry.** Clean Git diffs and byte-identical reruns strictly beat random UUIDs, and KiCad 10 accepts any valid RFC-4122 UUID format identically.
2. **Default Behavior When Schematic Is Missing or Out of Sync With Board:**
   - *Choice:* On standalone `.kicad_pcb` files without a sibling `.kicad_sch` (or stale netlist), should the Intent Engine run board-only heuristics automatically with lower confidence badges (`Medium`), or fall back to pure `.kicad_dru`/netclass rules unless the user opts in?
   - *Recommendation:* **Run board-only inference automatically for soft hints (order, diff-pair naming, BGA detection, power-net width suggestions shown clearly in the pre-run Intent table), while applying hard constraints only from high-confidence cues or explicit rules.** Users with only a `.kicad_pcb` still get smart routing without surprise hard failures.
3. **Head-to-Head Freerouting CI Gate Dependency:**
   - *Choice:* Should the Freerouting v2.6.0 head-to-head comparison (Sec 3.3) run as a manual/nightly release gate (`xtask router-vs-freerouting`, requiring a local Java + `freerouting-2.6.0.jar` cache outside the repo) while the offline Rust T1–T5 suite runs on every PR/merge?
   - *Recommendation:* **Yes: keep every PR/merge gate 100% offline pure-Rust (`KELVIN_OFFLINE=1`), and run the Freerouting v2.6.0 head-to-head nightly and before every release** so Kelvin's core build never depends on Java or GPL-disputed third-party jars.
4. **High-Voltage Creepage Strictness Without Explicit `.kicad_dru`:**
   - *Choice:* When the Intent Engine detects `>= 60 V` / AC mains from schematic symbols alone (no `.kicad_dru` creepage rule), should IEC 60664 spacing be enforced as a **hard error** (may leave nets unrouted if pads are too close) or a **hard preference + prominent safety warning**?
   - *Recommendation:* **Enforce as a hard constraint by default with a prominent pre-run badge and explicit override toggle.** Silently routing mains traces at 0.2 mm signal clearance is a physical safety hazard; failing loudly with the exact creepage gap needed protects the user.

---

## 10. Review Round 1

Answers to the seven design challenges raised before implementation, backed by fresh measurements on `/Users/hridyaagrawal/kelvin-build/target-install/release/kelvin` (commit `98a8c364c`; raw logs in `router-evidence.md` Section 7).

### 10.1 Blind Human Keepability Gate & Least-Trusted Proxy

Automated proxies catch regressions fast, but a router tuned only against geometric proxies can game them while producing boards an experienced hardware engineer still throws away. Before declaring full release readiness (Stage C / `v1.0`), Kelvin must pass a blind human gate.

#### Blind Evaluation Protocol
- **Boards (8 total, 2 per tier T1–T4):**
  - T1 (2L): `sonde xilinx`, `pic_programmer`
  - T2 (Dense 2L): `StickHub` (8 USB pairs), `multichannel_mixer`
  - T3 (4L/6L): `One-Air-Max`, `CM5_MINIMA_3`
  - T4 (8L–12L): `RoyalBlue54L-Feather`, `vme-wren` (DDR4 Byte0+1 BGA region crop)
- **Variants per board (3, randomized per board and judge):** (1) original human designer, (2) Kelvin, (3) Freerouting v2.6.0 (run per Section 3.3 head-to-head protocol, re-imported into KiCad 10, zones refilled). Variants are labeled `A`, `B`, `C` using a per-judge shuffled key kept outside the judging directory.
- **Judges:** **5 working hardware engineers** (at least 3 with shipped 4L+ commercial boards; odd count prevents ties). Total review load: `8 boards x 3 variants = 24` blind packets (~45 min per judge).
- **Verdict scale & mandatory tags:** Each packet receives one verdict:
  - **`Keep`** (ready for fab as-is, or `<= 5 min` cosmetic polish)
  - **`Fix`** (good base, needs `10–30 min` targeted touch-up)
  - **`Redo`** (faster to rip up and route by hand)
  Every `Fix` or `Redo` requires at least one fixed taxonomy tag (`diagonal_slashes`, `swiss_cheese_vias`, `split_return_plane`, `thin_power_or_decap`, `bad_diff_pair_or_skew`, `acid_trap_or_pad_entry`, `tight_dfm_hugging`, `bga_choke`, `crosstalk_or_analog`, `weird_detour`, `other`) plus a one-sentence explanation.
- **Anti-tells rendering & blinding rules (so source cannot be guessed):**
  1. Render all 3 variants through the exact same Kelvin headless `--snap` renderer at identical 300 dpi scale, identical KiCad-neutral dark theme, identical camera crop, and identical layer pack: (a) all-Cu composite + `Edge.Cuts` + faint courtyards, (b) `F.Cu` + `F.Fab`, (c) `B.Cu` + `B.Fab`, (d) each inner Cu layer individually, (e) 2 standardized 4x detail zooms on the densest IC/BGA/diff-pair zone.
  2. Hide silkscreen text, title blocks, timestamps, and DRC overlay markers; re-fill all zones with the exact same KiCad 10 zone filler so pour fillet/hatch styles match; normalize teardrops identically across all 3 renders (hide teardrops in the blind render while auditing real teardrops separately in DRC) so designer teardrops or Freerouting's missing teardrops do not unmask the source.
  3. Attach an identically formatted one-line blind electrical header to each packet: `Unconnected: N | KiCad DRC errors: E | Vias: V | Length: L mm | Max pair skew: S mm`.
  4. Calibration sanity check: verify judges mark `>= 80%` of anonymous human originals as `Keep` or `Fix` (if any judge marks `> 40%` of human originals `Redo`, investigate rubric drift before aggregating).
- **Pass bar for Stage C (`v1.0`):** Across all `40` judge-board ratings (`8 x 5`):
  1. Kelvin achieves **`Keep + Fix >= 80%`** and **`Keep >= 50%`** overall (`>= 60% Keep` on T1–T2, `>= 40% Keep` on T3–T4).
  2. Kelvin achieves **`Redo <= 15%`** overall, with **0 boards** receiving a majority (`>= 3/5`) `Redo` vote.
  3. Kelvin strictly beats Freerouting v2.6.0 on overall `Keep` rate and scores higher median verdict (`Keep=2, Fix=1, Redo=0`) on **at least 7 of 8 boards** (0 losses).
  4. Kelvin's `Keep` rate stays within `<= 20` percentage points of the anonymous human original on T1–T2 and `<= 30` points on T3–T4.
- **Feedback loop from judge reasons to automated metrics:** Any tag cited by `>= 2` judges on `>= 2` boards (or attached to any `Redo`) must become a deterministic computable metric + corpus gate before the next milestone. Examples: `"diagonal slashes across DIP/QFN"` -> `courtyard_diagonal_crossing_mm`; `"clustered vias near connector"` -> `via_density_peak_per_cm2`; `"weird detour in open space"` -> `open_space_detour_ratio`; `"asymmetric diff-pair exit"` -> `breakout_asymmetry_mm`.

#### Which Proxy I Trust Least (and Why)
**`H/V segment length share` (`>= 70%`)** is the weakest and most gameable proxy in Sections 1–3. A router can score **100% H/V share** by turning smooth 45-degree transitions into ugly Manhattan staircases (inflating bend count and segment count 3x), or by using rigid 90-degree corners that worsen high-speed impedance and acid-trap risk. Worse, dense SMD boards like `StickHub` have human originals at only **50.1% H/V (48.6% 45-degree)**, so forcing `>= 70%` H/V actively degrades SMD layouts.

**Amendment applied to Section 3:** Demote raw `H/V share >= 70%` from a universal target to a T1-only diagnostic paired with **`bend_count <= 1.25x designer`** (which kills staircase gaming) and **`courtyard_diagonal_crossing_mm <= 1.25x designer`** (which measures actual diagonal-slash ugliness across components).

---

### 10.2 Intent Engine Ground Truth, Label Store & Damage-Ordered Hard Thresholds

#### Corpus Label Sources & Exact Net Inventory
Surveyed directly from `/Users/hridyaagrawal/kelvin-ref/kicad/demos/` (connected non-`unconnected-*` nets):

| Board | Connected Nets | Existing Netclasses | `.kicad_dru` Rules | Ground-Truth Source & Split |
| --- | ---: | --- | :-: | --- |
| `ecc83-pp` | 13 | `Default` only | 0 | 100% hand + schematic (`dev`) |
| `sonde xilinx` | 42 | `Default` only | 0 | 100% hand + schematic (`holdout`) |
| `pic_programmer` | 34 | `Default`, `POWER` | 0 | Netclass + 100% hand (`dev`) |
| `StickHub` | 47 | `Default` only | 0 | 100% hand + schematic (`dev`) |
| `multichannel_mixer` | 80 | `Default` only | 0 | 100% hand + schematic (`holdout`) |
| `RoyalBlue54L-Feather` | 95 | `Default`, `USB_DIFF` (4) | 0 | Netclass + 100% hand (`holdout`) |
| `One-Air-Max` | 156 | `Default` only | 0 | 100% hand + schematic (`dev`) |
| `interf_u` | 173 | `Default`, `Power` | 0 | Netclass + 100% hand (`holdout`) |
| `kit-dev-coldfire-xilinx` | 209 | `Default`, `POWER` | 0 | Netclass + 100% hand (`holdout`) |
| `CM5_MINIMA_3` | 220 | `Default`, `100ohm`, `50ohm`, `90ohm` | 0 | Netclass + 100% hand (`dev`) |
| `jetson-agx-thor` | 1,387 | 7 (`85Ohm-diff_*`, `90Ohm-diff_*`, 391 assigns) | 5 | All 391 explicit + 150 stratified hand (`holdout`) |
| `vme-wren` | 1,800 | 10 (`DDR4_BYTE0..3`, `DDR4_CMD`, `FPGA_*`, `zse_50r`) | 11 | All DRU/class + 150 stratified hand (`dev`) |
| 4 synthetic fixtures (T5) | ~120 | Explicit HV, mixed-signal, RF, 1L | yes | 100% hand (`dev` + contract guards) |

- **Where labels live:** `xtask/fixtures/router/intent_labels/<board_slug>.toml` (versioned TOML records: `net`, `role`, `pair_mate`, `bus_group`, `source = "dru" | "netclass" | "schematic" | "hand"`, `reviewed_by`).
- **Who writes & signs off hand labels:** The S4 authoring lane drafts labels by inspecting each board's `.kicad_sch` and component datasheets; **one independent working hardware engineer** from the owner's pool reviews and signs off the diffs before freezing (`reviewed_by` field mandatory).
- **Anti-overfitting holdout rule:** The `>= 95%` precision/recall gate is measured strictly on the **held-out split** (`sonde xilinx`, `multichannel_mixer`, `RoyalBlue54L-Feather`, `interf_u`, `kit-dev-coldfire-xilinx`, `jetson-agx-thor`, ~1,140 labeled nets), never only on the `dev` split.

#### User Visibility When Inference Is Wrong & Damage-Ordered Hard-Constraint Thresholds
When inference misclassifies a net, a **false positive on a hard constraint** causes false unroutability (giant clearances or bogus diff-pair coupling blocking valid pins), while a **false negative on a safety/power role** causes hardware damage (mains arcing, burnt power trace, broken USB/DDR link). Every non-`Signal` inference is therefore displayed pre-run in the Intent Summary with its `Evidence` chips, confidence badge, and a `[Hard]` / `[Soft]` tag, with one-click override (`Change Role`, `Demote to Soft`, `Protect`).

Roles ordered strictly from **highest to lowest damage if misclassified**:

| Rank | Role | Primary Misclassification Risk | Hard-Constraint Confidence Threshold | Behavior Below Threshold |
| :-: | --- | --- | :-: | --- |
| 1 | `HighVoltage` | FN: safety/arcing hazard; FP: impossible clearance on LV pads | **`>= 0.90`** (or explicit `.kicad_dru`) | At `0.60–0.89`: emit **blocking pre-run safety banner** requiring 1-click user confirm; never silently ignore or silently fail |
| 2 | `RfProtected` | FN: wrecks tuned antenna/stub; FP: refuses to route ordinary net | **`>= 0.85`** (protect existing copper); **`>= 0.92`** (hard 50-ohm width on unrouted net) | Below threshold: protect existing arcs/stubs only; treat 50-ohm width as soft preference |
| 3 | `Ground` / `Power` | FN: thin trace overheats or plane dropped; FP: wide track chokes fine-pitch pin | **`>= 0.85`** (power symbol / `PowerIn`+`PowerOut` / zone match) | At `0.60–0.84`: soft width preference with automatic pad neck-down, never hard fail |
| 4 | `DiffPair` | FP: forces coupling/skew on unrelated nets; FN: USB/PCIe link fails | **`>= 0.90`** (matched suffix on **same IC** + schematic/interface evidence or class) | At `0.65–0.89`: soft paired routing bias, no hard skew/uncoupled failure |
| 5 | `Clock` | FN: crosses plane split (EMI fail); FP: plane-split ban blocks slow GPIO | **`>= 0.85`** (crystal/oscillator topology or IC clock pin function) | At `0.60–0.84`: soft plane-split penalty (`12.0`), never `INF` ban |
| 6 | `Decoupling` | FN: high PDN loop inductance; FP: minor order shift | **`>= 0.80`** (priority ordering only, never fails a net) | Soft routing order only |
| 7 | `HighSpeedBus` | FP: wastes serpentine area on slow GPIO bus; FN: DDR timing miss | **`>= 0.92`** for hard length matching (or `.kicad_dru`/DDR); **`>= 0.75`** for corridor grouping | Below `0.92`: shared corridor ribbon only, zero hard meander failure |
| 8 | `SwitchNode` | FN: switching EMI; FP: slightly wider short stub | **`>= 0.85`** (switching IC `SW/LX` + inductor + FET/diode node) | Soft short-wide + aggressor spacing preference |
| 9 | `AnalogSensitive` | FN: digital crosstalk degrades SNR; FP: 3W spacing adds congestion | **`>= 0.85`** for hard 3W clearance; **`>= 0.65`** for soft crosstalk cost | Soft PathFinder crosstalk cost (`+8.0`), relaxes under congestion |
| 10 | `ResetStrap` / `Signal` | Minimal (ordering only) | **Never hard** | Default routing |

---

### 10.3 Staged Release Cut (Honest Dependency Analysis)

Shipping nothing until S11 is too late. However, testing the natural Stage A / B / C split against our empirical data reveals one critical technical boundary:
- **Simple/medium 2-layer boards (`ecc83`, `sonde xilinx`, `pic_programmer`) DO NOT require PathFinder to become 100% clean and keepable.** Their failures today come from dropped `ItemRef::Zone` pours (`PlaneMap` fixes this), missing B.Cu pad neck-down/sizing (`Spec::sizes` + `Intent`), and diagonal slashes (`pcb_route_dfm`).
- **Dense SMD 2-layer (`StickHub`, `multichannel_mixer`) and 4-layer+ boards (`One-Air-Max`, `CM5_MINIMA_3`) CANNOT ship cleanly without the 3D Global PathFinder + Corridor Detailed Router.** On `One-Air-Max`, sequential 50 um voxel A* times out past 360 s even before optimization, and on `StickHub`/`multichannel_mixer` early nets choke channels leaving 16–22 opens. Stage B therefore must **honestly scope to simple/medium 2L whole-board + partial routing on any layer count**, and **not** claim 4L whole-board until Stage C.

| Stage & Release | Steps Included | Requirements Met | Benchmark Rows Green | Release Notes MAY Claim | Release Notes MUST NOT Claim |
| --- | --- | --- | --- | --- | --- |
| **Stage A (`v0.3`)** *Correct, Fast, Measured Core* | `S1`, `S2`, `S3` (includes `D13` `.kicad_dru` commit fix) | R24, R28, R30, R32, R35; fixes D1–D6, D9–D11, D13 | `ecc83` 100% <= 0.3 s; `sonde` >= 96% <= 1.0 s byte-identical; `StickHub` >= 3x faster (`<= 20 s`); `vme-wren` DDR4 >= 6/9 `<= 10 s` (vs 1/9 in 46 s); `jetson` 12-net `<= 2 s` (vs 9.6 s); cancel `<= 200 ms` | Native deterministic Rust router; 3x–10x faster partial routing; `.kicad_dru` area rules honored; instant cancel with clean checkpoint; zero self-crossings | Whole-board 4L+, automatic circuit intent, BGA escape, matched diff pairs, or "designer-keepable" whole-board layouts |
| **Stage B (`v0.4`)** *Intent, Planes, Trust & Clean 2-Layer* | `S4`, `S5`, `S9`, `S10`, `S11a` (UI Intent/Trust + Agent Job API) | R1–R5, R11–R12, R15–R23, R25, R27 (cutouts/panels), R29, R33 | **T1 100% keepable** (`ecc83`, `sonde`, `pic_programmer` 100%, `<= 5 s`, 0 DRC, clean corridors & DFM margin, zones intact); `synth_hv_creepage` 0 errs; 2L local nudge repair `<= 2 s` (`>= 95%` untouched) | Schematic+board Intent Engine (power as power, zones stay filled, HV creepage); non-destructive existing-copper trust + Keep-and-Reroute + local repair; keepable **small/medium 2L boards** and **targeted partial routing on any board** | Whole-board dense SMD 2L (`StickHub`), whole-board 4L/6L/8L (`One-Air-Max`, `CM5`), BGA escape, or matched high-speed diff pairs/DDR4 |
| **Stage C (`v1.0`)** *Full-Board Multi-Layer & High-Speed* | `S6a–c`, `S7a–c`, `S8`, `S11b` (steering guides + placement UI) + Blind Human Gate | All v1 R1–R35 (adds R6–R10, R13–R14, R26) | **ALL T1–T5 rows** (`StickHub` >= 98% & 8 USB pairs `<= 0.15 mm` skew; `One-Air-Max` >= 97% `<= 45 s`; `CM5` >= 96% `<= 60 s`; `RoyalBlue54L` >= 95% `<= 45 s`; `vme-wren` DDR4 Byte0 100% `<= 15 s`; `jetson` 32 nets >= 95% `<= 30 s`) + Freerouting v2.6 win + Blind Human Gate pass | Whole-board multi-layer autorouter (2L–12L BGA & high-speed) beating Freerouting v2.6.0 end-to-end with 0 KiCad DRC errors and verified blind engineer keepability | Distributed RF stub/filter synthesis, non-planar 1L auto-jumpers, rigid-flex stackup zones, or multi-threaded speedup (all v2) |

---

### 10.4 Splitting S6 & S7 Into Single-Lane Steps (`<= 1,500` LOC) & Parallel Waves

Each split step touches disjoint files, stays under `~1,100` changed lines, and closes on its own automated gate:

| Step | Est. LOC | Exclusive Files Touched | Responsibility | Passing Gate (Test Kind per AGENTS.md) |
| :-: | ---: | --- | --- | --- |
| **`S6a`** | ~800 | `core/pcb_route_global/mod.rs`, `grid.rs`, `capacity.rs` *(new)* | 3D `GlobalGrid` construction, static obstacle/cutout/keepout capacity subtraction, `PlaneMap` split-edge flags, silkscreen/hole/courtyard flags, frozen `GlobalCorridor` interface | `[hand-computed / property check]` Synthetic grid capacity matches exact geometry; `[corpus gate]` designer copper on `StickHub`, `One-Air-Max`, `CM5` fits `<= 1.05x` edge capacity on `>= 98%` of edges; build `< 50 ms`, RAM `< 4 MB` |
| **`S6b`** | ~1,100 | `core/pcb_route_global/flute.rs`, `pathfinder.rs` *(new)* | FLUTE degree 2–9 RSMT lookup + Prim-Dijkstra (`> 9` pins) + 3D PathFinder negotiated congestion with plane-split ban, bus ribbons, steering-guide bias | `[corpus gate]` PathFinder converges to `overflow == 0` in `<= 2 s` on `One-Air-Max` (4L) and `CM5` (6L), `<= 3 s` on `RoyalBlue54L` (8L), with 0 high-speed plane splits |
| **`S6c`** | ~500 | `core/pcb_route_global/advice.rs` *(new)*, `core/pcb_route_explain.rs` | Residual congestion & crossing-spike detector; virtual 90°/180°/270° rotation & ±2 mm shift evaluator on unlocked non-connector footprints | `[hand-computed / property check]` `synth_flipped_ic` recommends rotating the flipped IC 180° with `>= 50%` predicted crossing reduction in `< 100 ms` |
| **`S7a`** | ~1,100 | `core/pcb_route_fast_emit.rs` *(new)*, `core/pcb_route_field.rs` | Corridor-restricted multi-res search (100/25 um, halo 1 -> 2 -> bbox) + **Direct-Emission Fast Path** (Sec 10.5) invoking `LinePlacer`/`Shove` only on collisions + `ProtectMask` enforcement | `[corpus gate]` `One-Air-Max` & `CM5` complete whole-board without timeout (`<= 60 s`); `vme-wren` 15-net legalizes in `< 1.0 ms/conn` (vs 190.9 ms today); `[contract guard]` `ProtectMask` copper SHA-256 identical |
| **`S7b`** | ~700 | `core/pcb_route_ripup.rs` *(new)*, `core/pcb_route_limits.rs`, `core/pcb_route_auto.rs` | Minimum-crossing unlocked blocker finder (`<= 4` nets, never `ProtectMask`), negotiated rip-up history, atomic swap/rollback, top-level pipeline wiring of `S6b`+`S7a`+`S7c` | `[corpus gate]` T2 `StickHub`/`mixer` `>= 98%`, T3 `One-Air-Max` `>= 97%` (`<= 45 s`), `CM5` `>= 96%` (`<= 60 s`), `RoyalBlue54L` `>= 95%` (`<= 45 s`), 0 KiCad DRC errors |
| **`S7c`** | ~1,000 | `core/pcb_route_escape.rs` *(new)* | True BGA/QFN detector (`PadProp::Bga` or `>= 4x4` grid), region-aware `.kicad_dru` fanout sizing, quadrant power dogbones, min-cost max-flow inner-ball ordered escape | `[pins bug]` SO-8 PowerPAD never triggers BGA fanout; `[corpus gate]` `vme-wren` DDR4 Byte0 escapes & routes 9/9 (`<= 15 s`), `jetson` 32-net `>= 95%` (`<= 30 s`) |

#### Parallel Execution Waves (Zero Overlapping Files Within Any Wave)
- **Wave 1 (after S5):** **`S6a`** (`pcb_route_global/{mod,grid,capacity}.rs`) **||** **`S7c`** (`pcb_route_escape.rs`, depends only on `Spec::sizes_at` + `Intent` + `PlaneMap`).
- **Wave 2 (after S6a):** **`S6b`** (`pcb_route_global/{flute,pathfinder}.rs`) **||** **`S7a`** (`pcb_route_fast_emit.rs` + `pcb_route_field.rs`, programmed against `GlobalCorridor` frozen in `S6a`).
- **Wave 3 (after S6b + S7a + S7c):** **`S6c`** (`advice.rs` + `explain.rs`) **||** **`S7b`** (`ripup.rs` + `limits.rs` + `auto.rs`) **||** **`S8`** (`couple.rs` + `pair.rs` + `tune.rs`).

---

### 10.5 Legalization Cost at Scale (`LinePlacer` Measured, Extrapolated & Fallback)

We measured `lay_ms` per accepted connection (`FieldStats::lay_ns / laid`, zero retries where `searched == found == laid == routed`) directly on `98a8c364c` across 8 boards:

| Board | Layers / Pads | `.kicad_dru` Rules | Mode / Subset | Accepted (`laid`) | `lay_ms` Total | **`lay_ms / conn`** | Extrapolated Whole-Board `LinePlacer` Only |
| --- | --- | :-: | --- | ---: | ---: | ---: | --- |
| `ecc83-pp` | 2L / 33 | 0 | Whole | 14 | 2.38 ms | **0.17 ms** | 0.002 s (14 conns) |
| `pic_programmer` | 2L / 247 | 0 | Whole | 102 | 31.47 ms | **0.31 ms** | 0.03 s (86 conns) |
| `StickHub` | 2L / 278 | 0 | Whole / 20-net walk / shove / USB pair | 553 / 31 / 31 / 8 | 1,385.7 / 139.4 / 98.9 / 106.0 ms | **2.51 / 4.50 / 3.19 / 13.25 ms** | 0.3–1.4 s (124 conns) |
| `One-Air-Max` | 4L / 655 | 0 | 20-net walkaround | 21 | 4.60 ms | **0.22 ms** | ~0.1–0.8 s (~320 conns) |
| `CM5_MINIMA_3` | 6L / 633 | 0 | 20-net walkaround (9 vias) | 25 | 27.93 ms | **1.12 ms** | ~0.4–1.5 s (~330 conns) |
| `RoyalBlue54L` | 8L / 428 | 0 | Tight pour subset | 1 | 10.35 ms | **10.35 ms** | ~2.1–4.0 s (~200 conns) |
| **`jetson-agx-thor`** | 10L / 4,862 | **5** | 12-net walkaround (12/12) | 12 | 2,021.57 ms | **168.46 ms** | **~470 s (7.8 min)** on ~2,800 conns |
| **`vme-wren`** | 12L / 6,883 | **11** | 15-net walk / shove / 1 vs 4 conn | 15 / 15 / 1 / 4 | 2,863.9 / 2,357.9 / 200.3 / 804.8 ms | **190.93 / 157.20 / 200.28 / 201.20 ms** | **~668 s (11.1 min)** on ~3,500 conns |

#### Smoking-Gun Root Cause Found (`Defect D13`)
Inspecting `crates/engine/src/router/pns_kicad_iface/commit.rs:103-109` revealed why `lay_ms/conn` jumps **170x** on `jetson` and `vme-wren`:
```rust
if self.rules.engine().rules.iter().any(|rule| !rule.is_implicit()) {
    return false;
}
```
Whenever a board has **any** non-implicit `.kicad_dru` rule, `KicadIface::committed()` unconditionally returns `false`, forcing `Worlds::rebuild()` (`pcb_route_auto.rs:93-101`) to clone the entire `Board` and rebuild `DrcEngine`, `BoardRules`, `PnsNode`, and `PnsIndex` on **every single accepted connection** (`~190 ms` linear per commit: 1 conn = `200.3 ms`, 4 conns = `804.8 ms`).

#### Do the 45–60 s Targets Survive?
- **On T3 boards without `.kicad_dru` (`One-Air-Max`, `CM5`, `RoyalBlue54L`):** Yes (`0.22–10.35 ms/conn` -> `< 4 s`), **unless** the user adds a single `.kicad_dru` rule, which immediately triggers D13 and blows the budget.
- **On T4 boards with `.kicad_dru` (`jetson`, `vme-wren`) or any dense 3,000+ connection board:** **NO.** Today's `LinePlacer` + `Worlds::rebuild` path burns 470–668 s on whole-board T4, and even after fixing D13, tracing every clean corridor segment through interactive `LinePlacer::move_to()` + `PcbnewRuleResolver` at 5–15 ms/conn across 3,500 connections x 2–3 rip-up passes burns 35–150 s.

#### Architectural Fix & Promoted Fallback (Risk #4, Implemented in S1 & S7a)
1. **Fix D13 in S1 (`pns_kicad_iface/commit.rs:107`):** Update `Overlay` and incremental `BoardRules` track cache even when custom `.kicad_dru` rules exist, re-evaluating only rules whose region/net/layer scope intersects the new item's bbox (dropping `.kicad_dru` commit cost from `~190 ms` to `< 3 ms`).
2. **Direct-Emission Fast Path (`core/pcb_route_fast_emit.rs` in S7a):**
   - For the **~80–90% of connections** whose corridor search finds a collision-free path: convert vertices directly to canonical 45°/90° `BoardTrack::Track` + `BoardTrack::Via` (with exact pad-center entry and region-specific `Spec::sizes_at` sizes) and validate in **`< 0.3 ms`** against `RTree` + local `DrcEngine` (`drc_local_bbox`). Skip `LinePlacer` entirely when clean.
   - Invoke KiCad's `LinePlacer` / `DiffPairPlacer` / `Shove` **only on conflicts** (~10–20% of connections: tight pad breakouts needing walkaround, gentle shove of unlocked nets, coupled diff-pair pad breakouts, and Stage 6 meanders).
   - **Projected legalization total:** `<= 0.5 ms/conn` average -> `< 0.2 s` on `One-Air-Max`/`CM5`, `< 1.8 s` even on whole-board 3,500-connection `vme-wren`. The 45–60 s targets now hold with `> 10x` margin.

---

### 10.6 Interactive Feel ("Beat KiCad Everywhere") & Measured `One-Air-Max` Zone Refill

#### Measured Zone Refill & Local DRC Today (`98a8c364c`)
Measured via `zone.unfill` -> `zone.fill`, footprint move `0.5 mm` -> `zone.fill_dirty`, and `kelvin.drc.local`:

| Board | Total Zones | Cold Full `zone.fill` | Warm Full `zone.fill` | Move Big IC + `zone.fill_dirty` (Touched Zones) | Move 2-Pad Part + `zone.fill_dirty` | `kelvin.drc.local` (Big IC) |
| --- | ---: | ---: | ---: | --- | --- | ---: |
| `StickHub` (2L) | 5 | 84 ms | 20 ms | **78 ms** (3 zones, `U1` 48p) | 80 ms (1 zone, `C11`) | 36 ms |
| **`One-Air-Max` (4L)** | **37** | **355 ms** | **72 ms** | **261 ms** (4 zones, `U1` 37p) | **27 ms** (4 zones, `D1`) | **53 ms** |
| `CM5_MINIMA_3` (6L) | 14 | 453 ms | 56 ms | **451 ms** (6 zones, `Module301` 102p) | 367 ms (2 zones, `C703`) | 146 ms |
| `RoyalBlue54L` (8L) | 267 | 494 ms | 108 ms | **413 ms** (44 zones, `U5` 67p) | 242 ms (1 zone, `C9`) | 103 ms |
| `vme-wren` (12L, 6,883p) | 128 | **6,328 ms** | 352 ms | **131 ms** (6 zones, `IC14` 784p) | 137 ms (6 zones, `C532`) | **1,386 ms** |

#### Verdict on 2 s Local Repair After a Footprint Nudge
- **On `One-Air-Max` (37 zones), `StickHub`, `CM5`, and `RoyalBlue54L`: YES, `<= 2.0 s` is realistic today.** Moving 37-pad `U1` on `One-Air-Max` takes `3 ms` move + `~350–600 ms` corridor fast-emit reroute + **`261 ms` `zone.fill_dirty` (4 touched zones)** + **`53 ms` `drc.local`** = **`0.67–0.92 s` total** (`> 2x` headroom inside 2 s).
- **Critical constraint & giant-BGA tier:** Local repair MUST call `zone.fill_dirty` (never cold full `zone.fill`, which costs `6,328 ms` on `vme-wren`) and `drc.local`. On `vme-wren`, even with `zone.fill_dirty` at `131 ms`, `drc.local` on a 784-pad FPGA alone takes `1,386 ms` before routing 100+ moved pins. Therefore the local-repair SLA is explicitly tiered: **`<= 2.0 s` for T1–T3 and `<= 64`-pad parts on T4**, and **`<= 5.0 s` for giant BGAs (`> 64` pads on 10L–12L boards)**, drawing repaired tracks on canvas in `<= 300 ms` while `zone.fill_dirty` completes in the background.

#### Interactive User Feel Targets (Added to Section 3)

| Interactive Milestone | T1 (Small 2L) | T2 (Dense 2L) | T3 (4L–6L) | T4 (8L–12L Partial / 8L Whole) |
| --- | ---: | ---: | ---: | ---: |
| Intent table preview ready | `<= 30 ms` | `<= 50 ms` | `<= 100 ms` | `<= 250 ms` |
| **Time to first visible copper** (first clean batch on canvas) | **`<= 150 ms`** | **`<= 300 ms`** | **`<= 800 ms`** | **`<= 1.5 s`** |
| **Time to first complete (unoptimized) board** (`Fast` / pre-DFM) | **`<= 1.0 s`** | **`<= 5.0 s`** | **`<= 15 s`** | **`<= 10 s` (partial) / `<= 35 s` (8L)** |
| Final polished board (DFM + verified refill) | `<= 5.0 s` | `<= 20 s` | `<= 45–60 s` | `<= 30 s` (partial) / `<= 45 s` (8L) |
| Local repair after footprint nudge (`zone.fill_dirty` + `drc.local`) | **`<= 0.5 s`** | **`<= 1.0 s`** | **`<= 2.0 s`** | **`<= 2.0 s` (`<= 64p`) / `<= 5.0 s` (`> 64p` BGA)** |
| Stop / Cancel to clean checkpoint | `<= 100 ms` | `<= 150 ms` | `<= 200 ms` | `<= 200 ms` |

---

### 10.7 Agent Job Contract, Byte Budgets & Worked `pic_programmer` Example

An agent calling Kelvin through MCP `do` (`kelvin.apply(...)` / `kelvin.autoroute.*`) uses an explicit **five-verb job protocol** so long multi-layer runs never block an MCP call, intent is inspectable and patchable as structured JSON, cancel always commits a DRC-clean checkpoint, and every reply obeys strict byte caps with deterministic cursor pagination:

| Verb | Sync / Async | Hard Reply Budget | Purpose |
| --- | :---: | ---: | --- |
| `board.autoroute.intent` | Sync (`< 100 ms`) | `<= 8 KB` default (`<= 32 KB` full) | Inspect role counts + patchable net table (`only_non_signal: true` default; cursor pagination for 1,800-net boards) |
| `board.autoroute.start` | Async (`wait_ms` up to `15,000`) | `<= 512 B` (running) / `<= 16 KB` (done) | Start background job with `intent_rev` + `intent_overrides`; small boards finish inside `wait_ms` in 1 call; large boards return `job_id` |
| `board.autoroute.status` | Sync (`< 5 ms`) | `<= 2 KB` (running) / `<= 16 KB` (terminal) | Poll stage, progress, clean checkpoint; on `complete`/`partial`/`time_budget`, returns **every open connection** (or first 60 + `failed_omitted` + `failed_cursor`) and top-5 `placement_advice` |
| `board.autoroute.cancel` | Sync (`<= 200 ms`) | `<= 4 KB` | Cancel run, commit best DRC-clean checkpoint when `keep_best: true` (default), return partial summary + open list |
| `board.autoroute.accept` | Sync (`< 50 ms`) | `<= 2 KB` | `mode: "all" | "discard" | "keep_and_reroute"` with `keep_nets` / `keep_regions_mm` (writes `ProtectMask` without manual locking) |

#### Worked Example on `pic_programmer` (Exact Measured UTF-8 Byte Sizes)

**1. Inspect Intent (`req: 95 B` compact -> `res: 1,270 B` compact / `2,053 B` pretty):**
```json
{"command":"board.autoroute.intent","args":{"scope":"board","only_non_signal":true,"limit":50}}
```
```json
{
  "intent_rev": "rev_9c41f0",
  "board": "pic_programmer",
  "layers": ["F.Cu", "B.Cu"],
  "plane_layers": ["B.Cu"],
  "total_nets": 34,
  "role_counts": {"Ground": 1, "Power": 3, "Decoupling": 2, "Clock": 2, "ResetStrap": 1, "Signal": 25},
  "nets": [
    {"net": "GND", "role": "Ground", "conf": 0.99, "hard": true, "w_mm": 0.5, "clr_mm": 0.25, "vias": 1, "ev": ["sch_power_sym:GND", "zone:B.Cu"]},
    {"net": "VCC", "role": "Power", "conf": 0.98, "hard": true, "w_mm": 0.8, "clr_mm": 0.25, "vias": 1, "ev": ["netclass:POWER", "sch_power_sym:+5V"]},
    {"net": "VPP", "role": "Power", "conf": 0.95, "hard": true, "w_mm": 0.5, "clr_mm": 0.25, "vias": 1, "ev": ["netclass:POWER", "pin_type:PowerOut"]},
    {"net": "/pic_sockets/VCC_PIC", "role": "Power", "conf": 0.86, "hard": true, "w_mm": 0.5, "clr_mm": 0.25, "vias": 1, "ev": ["sch_power_pin:U1.14", "net_name:VCC_PIC"]},
    {"net": "/VPP{slash}MCLR", "role": "ResetStrap", "conf": 0.82, "hard": false, "w_mm": 0.25, "clr_mm": 0.25, "vias": 1, "ev": ["pin_func:MCLR", "net_name:MCLR"]},
    {"net": "/CLOCK-RB6", "role": "Clock", "conf": 0.74, "hard": false, "w_mm": 0.25, "clr_mm": 0.25, "vias": 1, "ev": ["net_name:CLOCK"]},
    {"net": "/PC-CLOCK-OUT", "role": "Clock", "conf": 0.72, "hard": false, "w_mm": 0.25, "clr_mm": 0.25, "vias": 1, "ev": ["net_name:CLOCK"]}
  ],
  "warnings": ["JP1.2 (/pic_sockets/VCC_PIC) is B.Cu SMD inside GND pour; pad neck-down 0.35 mm recommended"],
  "next_cursor": null
}
```

**2. Start Job With Intent Override (`req: 256 B` compact -> `res (running): 178 B` compact):**
```json
{
  "command": "board.autoroute.start",
  "args": {
    "scope": "board", "preset": "balanced", "time_budget_s": 30, "wait_ms": 2000,
    "protect_existing": true, "intent_rev": "rev_9c41f0",
    "intent_overrides": [{"net": "/pic_sockets/VCC_PIC", "min_width_mm": 0.35, "neck_down_mm": 0.25}]
  }
}
```
```json
{"job_id":"ar_01jf8k2m","status":"running","stage":"detailed_route","routed":52,"total":86,"elapsed_ms":2004,"budget_ms":30000,"checkpoint":{"routed":48,"drc_errors":0,"vias":3}}
```

**3. Terminal Partial Result With All 6 Open Connections & Placement Advice (`res: 1,749 B` compact / `2,575 B` pretty, well inside 16 KB cap):**
```json
{
  "job_id": "ar_01jf8k2m",
  "status": "partial",
  "elapsed_ms": 4820,
  "budget_ms": 30000,
  "summary": {"routed": 80, "total": 86, "drc_errors": 0, "vias": 4, "length_mm": 1512.4, "plane_splits": 0},
  "failed_total": 6,
  "failed_omitted": 0,
  "failed": [
    {"net": "/pic_sockets/VCC_PIC", "from": "JP1.2", "to": "U1.14", "at_mm": [148.81, 97.79], "layer": "B.Cu", "reason": "BlockedChannel", "blocker": "VCC@U1.14", "gap_um": 443, "need_um": 499, "fix": "Allow 0.35 mm neck-down at JP1.2 or shift JP1 +0.4 mm X"},
    {"net": "/pic_sockets/VCC_PIC", "from": "JP1.2", "to": "U2.14", "at_mm": [148.81, 97.79], "layer": "B.Cu", "reason": "BlockedChannel", "blocker": "VCC@U1.14", "gap_um": 443, "need_um": 499, "fix": "Same JP1.2 exit bottleneck; clearing JP1.2 resolves both"},
    {"net": "VCC", "from": "C6.1", "to": "U1.14", "at_mm": [122.10, 114.39], "layer": "F.Cu", "reason": "BlockedChannel", "blocker": "/DATA-RB7", "gap_um": 676, "need_um": 679, "fix": "Nudge /DATA-RB7 by 0.05 mm or drop VCC width to 0.75 mm"},
    {"net": "VCC", "from": "U4.8", "to": "C5.1", "at_mm": [79.76, 113.28], "layer": "F.Cu", "reason": "PlaneSplit", "blocker": "GND pour B.Cu", "gap_um": 210, "need_um": 250, "fix": "Route VCC segment on F.Cu with 1 via near U4.8"},
    {"net": "/DATA-RB7", "from": "P1.1", "to": "U5.13", "at_mm": [134.62, 108.45], "layer": "F.Cu", "reason": "BlockedChannel", "blocker": "/CLOCK-RB6", "gap_um": 188, "need_um": 250, "fix": "Allow shove on /CLOCK-RB6 or drop via to B.Cu"},
    {"net": "GND", "from": "C3.2", "to": "GND_zone:B.Cu", "at_mm": [115.44, 111.89], "layer": "B.Cu", "reason": "PlaneSplit", "blocker": "VCC track", "gap_um": 0, "need_um": 250, "fix": "Move VCC trunk 0.5 mm north to reopen B.Cu GND neck"}
  ],
  "placement_advice": [
    {"ref": "JP1", "action": "Shift +0.5 mm X or move to F.Cu", "reason": "B.Cu SMD pad JP1.2 sits 56 um tight against VCC bus", "crossing_drop": 2, "overflow_drop": 2}
  ],
  "next_cursor": null
}
```

**4. Early Cancel With Clean Checkpoint Kept (`req: 85 B` compact -> `res: 697 B` compact):**
```json
{"command":"board.autoroute.cancel","args":{"job_id":"ar_01jf8k2m","keep_best":true}}
```
```json
{
  "job_id": "ar_01jf8k2m",
  "status": "cancelled",
  "cancel_latency_ms": 64,
  "kept_checkpoint": true,
  "summary": {"routed": 52, "total": 86, "drc_errors": 0, "vias": 3},
  "failed_total": 34,
  "failed_omitted": 24,
  "failed_cursor": "f_0010",
  "failed": [
    {"net": "/pic_sockets/VCC_PIC", "from": "JP1.2", "to": "U1.14", "at_mm": [148.81, 97.79], "layer": "B.Cu", "reason": "BlockedChannel", "blocker": "VCC@U1.14", "gap_um": 443, "need_um": 499, "fix": "Allow 0.35 mm neck-down at JP1.2 or shift JP1 +0.4 mm X"},
    {"net": "/pic_sockets/VCC_PIC", "from": "JP1.2", "to": "U2.14", "at_mm": [148.81, 97.79], "layer": "B.Cu", "reason": "BlockedChannel", "blocker": "VCC@U1.14", "gap_um": 443, "need_um": 499, "fix": "Same JP1.2 exit bottleneck; clearing JP1.2 resolves both"}
  ]
}
```
