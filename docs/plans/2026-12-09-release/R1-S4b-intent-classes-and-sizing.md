# R1-S4b Analog, switch node, high voltage and RF nets are named, and the intent sets widths and spacing

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage B |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the detectors read part topology and the high-voltage rule is a safety rule. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (the detectors, the high-voltage policy), then the orchestrator |
| Size | M, about 1,000 changed lines (engine 520, tests 480) |
| Depends on | R1-S4a (types, precedence, labels, scorer), R1-S1c (sizes by area: the intent feeds `Spec::sizes`), R1-S2c (the synthetic `synth_hv_creepage` and `synth_mixed_analog` boards) |
| Blocks | R1-S5b (power widths), R1-S9b (margin uses the roles), R1-S11b (the intent table shows them) |
| Owns | `crates/engine/src/core/pcb_route_intent/` (`classes.rs`, `sizing.rs`, new files), `crates/engine/src/core/pcb_route_spec.rs` (`Spec::sizes`: one call into the intent), `xtask/fixtures/router/intent_labels/synth_*.toml` |
| Shares | `pcb_route_spec.rs` with R1-S1c (first) and R1-S4a (first); `ax/review/parts.rs` and `ax/review/signals.rs` with R1-S4a (first) |

## Outcome

- The four roles of spec 4.2 that the first release needs beyond power, ground, pairs and clocks are inferred with evidence and a confidence: `HighVoltage` (60 V and over, or mains symbols), `SwitchNode` (switching regulator `SW`/`LX`/`PH` pin with an inductor and a diode or FET on the net), `AnalogSensitive` (op-amp, ADC, DAC, audio and sensor inputs), `RfProtected` (antenna, coax connector, RF pins).
- The intent sets sizes: power track width from the rail's estimated current (the engine's calculator), vias per jump, a short wide switch node, creepage for high voltage from IEC 60664, 3W clearance of analog nets from clocks and switch nodes as a soft cost. Every size goes through `Spec::sizes` and never below a `.kicad_dru` or net class value.
- A board with a net at 60 V or more and no creepage rule shows a blocking safety banner at 0.60 to 0.89 confidence and enforces creepage as a hard constraint at 0.90 and over (spec 10.2 rank 1, owner question 4).
- Closes: R5 (power widths from the rail and high-voltage creepage), R9 (analog against clock and switch node), R10 (RF protection of existing copper; the 50-ohm width and ground-via fence are not in stage B), part of R4 (power widths; the order and the multi-via part are R1-S5b). R8's multi-via part is R1-S5b.
- Rows that turn green: `synth_hv_creepage.creepage_errors == 0` (stage B, spec S5 row), `synth_mixed.analog_spacing_ok` (R1-S2c's definition: every analog net keeps 3W from the synthetic clock and switch node, or the run says it relaxed), labelled-set scores for the four roles on the synthetic boards (precision and recall 1.0: they are hand-built contract guards, spec 10.2 row "synthetic fixtures"), `intent.false_hard == 0` on the corpus boards (no `HighVoltage` or `RfProtected` hard lock where the label says `signal`).
- Risk experiment: none.

## Findings covered

| Id | Sev | One line | Current anchor |
| --- | --- | --- | --- |
| R5, R9, R10 (requirements) | S2 | The router treats every net the same: a mains net is routed at 0.2 mm clearance; an analog input runs beside a clock | spec 2.3; `Spec::sizes` (`pcb_route_spec.rs:484`) reads only rules and classes |

## How the code works today

Power and ground come from `ax::review::rails` (R1-S4a). Switch-node, analog and RF detection do not exist: `ax::review::parts::Class` has `Active/Capacitor/Connector/Passive/Other` and no inductor, diode or FET class (`parts.rs`; read `class_of` for what the reference prefix and footprint decide). The calculators exist and are ports of KiCad's: `calc::track_width::calculate_width_m(current_a, thickness_m, delta_t_c, internal_layer) -> f64` (`calc/track_width.rs:60`; note: it is the IPC-2221 formula as `panel_track_width.cpp` uses it, line 133 of the file names it so, not IPC-2152 as the spec says), `calc::via_size::calculate(&ViaSizeInput) -> ViaSizeOutput` with `estimated_ampacity_a`, and `calc::electrical_spacing_iec60664::compute(&Iec60664Input) -> Iec60664Output { clearance_mm, creepage_mm, .. }` (`:436`), whose input needs a pollution degree, material group, insulation type, altitude and voltages (`:44`). `pcb::impedance::track_impedance` gives impedance for a width.

## Work, in order

1. **Labels first.** Add the four roles' hand labels for the two synthetic boards (R1-S2c builds them, and its README lists the intended nets) and a short list of corpus nets, one or two per role, where the schematic is unambiguous (the buck converter node of `pic_programmer`'s neighbours is not available: **look for them with the scorer's disagreement list, not by guessing**; if the corpus has no switch node or no analog input, the role is covered by the synthetic boards only and the report says so).
2. **Part classes.** Extend `Class` in `ax/review/parts.rs` with `Inductor` (reference `L`, or a footprint name with `L_` / `Inductor`), `Diode` (`D`), `Transistor` (`Q`), `Antenna`/`RfConnector` (footprint names `Antenna`, `SMA`, `U.FL`, `Coax`), found by reference prefix and footprint library, the same way `class_of` finds the others. The existing review passes read `Class` with a `match`; give the new variants a default arm that keeps their behaviour (run `cargo test -p kelvin-engine ax::review` unchanged).
3. **Detectors**, each a function from `(design, board, parts, rails)` to `Vec<(net, confidence, Evidence)>`; thresholds from the table of R1-S4a step 3:
   - `switch_nodes`: a net that touches an inductor pad, a diode or FET pad and a pin of an `Active` part whose pin name matches `SW|LX|PH|SWITCH|PHASE` (the pin function name from `pad.pin_function`), 0.90; the inductor and an active part's `SW`-named pin without the diode or FET, 0.75 (soft).
   - `analog_sensitive`: a net on a pin of an `Active` part whose pin function name matches `AIN|ADC|VIN\+|VIN-|INP|INN|IN\+|IN-|VREF|SENSE|AUDIO`, or on the input pin of an op-amp footprint by library name, 0.85; names `AIN*`, `ADC*`, `MIC*` alone, 0.60 (below the soft floor of 0.65 it only shows). Never a power or ground net.
   - `high_voltage`: a rail whose `Rail::Power(Some(v))` has `|v| >= 60`, or a net on a schematic symbol named `AC`, `MAINS`, `L`, `N`, `HV` that has a voltage property, 0.92; a net named `HV*`, `MAINS`, `230V`, `VBUS_HV` alone 0.65 (blocking banner, not enforced). The voltage is `est_voltage_v`; with no number, the policy of step 5 uses 230 V RMS for mains symbols.
   - `rf_protected`: a net on the signal pin of an antenna or RF connector footprint, or named `ANT*`, `RF_*`, 0.88; plus the existing copper that is a coplanar or microstrip line (an arc or a track of a net with RF role) is protected by default.
   Every detector's output goes through `merge` of R1-S4a, so a `.kicad_dru` or class value and overrides win.
4. **Sizing from the role** (`sizing.rs`, called by `Spec::sizes(point, layer, net)` after the rule and class lookup, taking the larger of the two for widths and clearances that must not go below a rule):
   - Power: `current = override or estimate_rail_current(net)`. The estimate (spec Algorithm 1): from a regulator's rated output if the part is in `calc/regulator_data.rs` (use its value), from a connector pin's rating, from a fuse's rating, else the default 1.0 A with the evidence "default current". `width = clamp(calculate_width_m(current, copper_thickness_m, 10.0, internal), 0.3 mm, 1.5 mm)` (copper thickness from `BoardStackup` for the layer; external or internal by layer position), never below the class width, never above the pad's smaller side times 1.0 within `2 x pitch` of a narrow IC pin (the neck-down is R1-S5b). Vias per jump: `ceil(current / via_ampacity)`, `via_ampacity = calc::via_size::calculate(drill and pad of the class via, applied_current_a = 1.0).estimated_ampacity_a`; recorded as `min_vias_per_jump`; used by R1-S5b.
   - Switch node: `width = max(0.5 mm, class width)`, short: a cost per mm of length in the field search (the weight of `Spec::via_cost`'s kind: a per-net length multiplier in the field's step cost; read `pcb_route_field.rs` step cost to find where a per-net factor goes: **Open for Neon** whether a length factor is acceptable in the field or the switch node is only ordered first (tier 1) and left to the field's own shortest path; recommendation: order only, in stage B).
   - High voltage: `Iec60664Input` with pollution degree 2, material group IIIa/IIIb (FR-4: `IIIa`), insulation basic, field inhomogeneous, altitude 2000 m, `rms_voltage_v = est_voltage_v`, `transient_overvoltage_kv` from the overvoltage category default (II for mains: 2.5 kV at 230 V), `pcb_material = true`. The result's `creepage_mm` and `clearance_mm`; the net's clearance is `max(class, clearance_mm, creepage_mm)` against every other net (the creepage over a board surface equals the spacing for copper on copper, a conservative simplification: say it in the evidence). **Open for Neon**: whether to use the creepage as the board clearance or to add a separate creepage check. Recommendation: use the larger as clearance (hard, a number the router and DRC both understand); do not invent a creepage path search.
   - Analog sensitive: a soft cost term, not a clearance: tiles near a clock or switch-node net's committed copper cost an extra, so the field avoids them if it costs little; it never blocks (spec 10.2: soft `+8.0`, relaxed under congestion). Implementation: the intent's `aggressor_class` and `victim_guard_mask` live in `NetIntent` (added now, because this is where they have a user); the field adds the cost when a tile's stamped copper belongs to an aggressor net within 3W of the victim width. **Open for Neon** if the field's tile has no per-net owner list (it stamps clearance, not owners): then the cost is added by the connection order only (analog nets routed before clocks have copper), and the 3W row is measured, not guaranteed. State the choice in the commit.
   - RF protected: `protect = true` for existing copper of the net; no new width.
5. **The high-voltage policy** (the owner decision, recommended default). At confidence 0.90 and over, or with an explicit rule: hard, as in step 4. At 0.60 to 0.89: the run does not start: `plan_only` and the intent table carry `blocking: [{ net, reason: "may carry 230 V; confirm or demote" }]`, and `board.autoroute` without a `confirm_hv: [net names]` argument or an override returns the refusal naming the nets (a structured refusal the agent can answer, R1-S11a). Below 0.60 no role.
6. **Tests and gates.** See Proof. Run the scorer on all corpus boards: `false_hard == 0` is the gate for the new roles as for the old.

## Proof

- **Creepage**, kind "checks logic no gate reaches" (expected value from IEC 60664, hand-computed from the table for 230 V RMS, pollution degree 2, material group IIIa: the number is in the test as a literal with the table row cited): `a_230_volt_net_gets_the_creepage_the_standard_gives_and_the_router_keeps_it`: on `synth_hv_creepage` (R1-S2c) route the board; expected: every distance between a mains net and any other net is at least the literal, and KiCad's DRC with the generated rule (`synth_hv_creepage` has none) shows 0 clearance errors. Mutation: apply the signal clearance to the net; the test fails with the named gap. This is also the spec's S5 row.
- **Banner**, kind "guards a contract": `a_net_that_may_be_mains_stops_the_run_until_confirmed`: a net named `HV_BUS` with no symbol: the call refuses and names it; with `confirm_hv` it runs. Mutation: skip the check; fails.
- **Rules win**, kind "pins a bug": `a_class_clearance_larger_than_the_standards_is_never_lowered`: a net class of 3 mm on the HV net and the standard giving 2.5 mm: result 3 mm. Mutation: assign the standard's value; fails.
- **Detectors**, kind "checks logic no gate reaches" (hand-built boards, expected by construction): `a_buck_node_is_found_by_its_inductor_diode_and_sw_pin`, `an_op_amp_input_is_analog_and_a_supply_pin_is_not`, `an_antenna_pad_net_is_rf`. Mutation per test: change the pin-name pattern; fails.
- **Existing review tests** unchanged (the gate of step 2).
- The scorer on corpus boards: print per-role counts. Quote the false hard count.

Neon reviews: the detectors' patterns, the creepage-as-clearance simplification, the soft analog cost design.

## Out of scope

- Impedance-controlled widths (`target_impedance_ohm`, `solve_coupled_width`): stage C with coupled pairs (R1-S8b).
- A creepage path search over slots and grooves (IEC 60664 minimum groove width): not in the first release.
- Escape of fine-pitch parts (stage C).
- Current estimation from the schematic's simulation or properties beyond the cues above.

## Owner decisions

1. **High-voltage strictness** (spec section 9, question 4). Recommendation (adopted above): hard at confidence 0.90 or an explicit rule, a blocking confirmation at 0.60 to 0.89. Default without an answer: as recommended.
2. **The default current of a rail with no cue**: 1.0 A (spec Algorithm 1). A wrong guess makes a thin power track on a 3 A rail. Recommendation: keep 1.0 A but mark the net `soft` and list it in the table as "default current", so the user sees the guess; the intent table of R1-S11b has the field to correct it.

## Dropped

The spec's IPC-2152 name: the engine has the IPC-2221 formula (KiCad's calculator); a different standard is not added for the first release.
