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
