# R1-S4b Intent classes and sizing
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commit: 0c2ba4271
Files changed: 13, led by sizing.rs, evidence.rs, pcb_route_connect.rs, pcb_route.rs and ax/review/parts.rs.
Steps done: 1 to 5. Step 6 needs the synthetic cases and the split scores.
Anchors: the calculator takes pcb_material. For 230 V, Pd2, MgIIIa and OvII on PCB material it gave 1.5 mm. The hand example in the package says 2.5 mm.
Ran: seat-router r2-resume-clean.log. The 230 V example, 3 mm class floor, confirmation, switch, analog, RF and relaxed channel passed. 22 passed overall, one window setup failure, five ignored.
Tests added: Confirmation, IEC and class floors, switch, RF and analog classification, capacitor priority. Mutations failed in r2-b6-red.log. Restored cases passed in r2-b6-restored.log at 0e8ee4f7e. The width ladder passed separately in r2-b6-chain.log after the midpoint correction in ca5ccae83.
Scenes: none.
Deviations: use the existing calculator with PCB material enabled. Inferred clearance adds private routing rules and the original project checks still run.
Unsure about: the two labelled synthetic boards and false hard constraints.
Lead's verdict: open.

f402e19b8 synthetic correct / predicted / labelled. Analog 1/1/2, clock 1/1/2, ground 4/4/4, high voltage 2/2/2, bus 0/8/0, power 1/1/1, signal 28/30/36.
Holdout missed all seven roles with 20 or more labels. SW_PUSH_SMALL matched the SMA substring. The three false hard RF nets on kit_dev were /IRQ-4, /IRQ-5 and Net-(ABRT_SW101-Pad1). ef03f4a20 now checks RF tokens and keeps name-only evidence soft. Retest pending. Labels unchanged.

6e69815e0 reads explicit Output Current, Current per Pin, Current Rating and fuse values in A or mA. RegulatorData has reference voltage and adjust-pin current only, no rated load. Never use iadj as a rated output. A named global mains symbol can now supply its Voltage field. Structural switch nodes precede pin-type power. Proof pending.
r2-dfm-guards-green.log passed 28/28 with the rating precedence, power-good, SMALL pushbutton, switch-node and original IEC tests. With Output Current precedence removed, the connector won at 5 A instead of the specified 2.5 A.
4aa182d6f. Field cells store slack without owners. Keep the ordering fallback, measure same-layer 3W over collinear runs longer than 5 mm and omit the verdict for missing or open /CLK or /AIN0. A strict boundary mutation failed the 6 mm split clock case. Restored 6/6. Separate private KiCad creepage rules test 2.5 mm fixture and 1.5 mm PCB settings. No inferred safety signoff.
4aa182d6f. Mixed 7 to 0 open, HV 4 to 0 with explicit confirmation of +230V and MAINS_N. Zero ordinary drc_new, added errors or overclaims. Separate gates both fail. /AIN0 close parallel over 35 mm, no relaxation. Synthetic roles still miss SENSE and /SPI_CLK and add eight D bus labels. Zero false hard.
Private KiCad separately refilled two copies with only a mains-to-logic creepage rule. Five findings at 2.5 mm including fixed R1 pads 1.5000 mm apart. Four at 1.5 mm. Both include GND zones 0.1505 mm from J1, R1 and R2. No safety signoff. Raw reports in ~/kelvin-build/release-exec/rows-4aa182d6f/creepage-{fixture,pcb}.json. Transient inferred rules do not survive a project refill.
9416afd12 checks base, checkpoints and final copper against original and inferred rules on a clone filled with project rules. Rejects existing narrow gaps and a new track over an otherwise clear pour without editing the board or rules. 25d0a3b2d keeps 0.60 name-only analog evidence at tier 4.
PC 40175 r2-hv-red.log. Removing the inferred check let mains-native-gap through. Removing the 0.65 floor put AIN0 at tier 1. PC 85710 r2-hv-green.log restored 8/8. The separate 40 by 20 mm pour with a persistent 2.5 mm rule routed 1/1. Private KiCad refill found 0 violations and 0 open, user settings unchanged. Archive rows-25d0a3b2d/private.json. The original compromised fixture remains a failed gate.
f61552bc5 optimized. The original confirmed HV fixture now refuses MAINS_N at (21.2500, 18.6000) mm. Actual 0.1505 mm versus 1.5 mm inferred minimum. No routed result. The separate 2.5 mm fixture requirement stays red. Mixed 7/7, no added KiCad DRC or overclaim, 35 mm close parallel, analog_spacing_ok false. Raw records in rows-f61552bc5.
3338bb18f. Committed copper on the same layer raises the search cost within three widths of an analog trace. A pin at 0.85 can steer routing. A name alone at 0.60 reports proximity and keeps identical copper to a plain signal. The first two candidates left 25 mm beside a clock. Passing the final pad to the tool once fixed the test. Removing the endpoint handling reproduced the 25 mm failure. Restored 66/66. See studio/pc-spend-proof.log.
