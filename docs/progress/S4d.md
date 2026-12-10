# S4d Stale and wrong results

Branch: t3/S4d. Package: docs/plans/2026-12-09-release/S4d-stale-and-wrong-results.md.

User task (autoplace toast): the designer runs Place Selected Footprints and keeps working while it runs. The refusal must say in one toast that the board changed while it ran and nothing moved, with no dialog and no lost edit. Shortest path: the existing toast with title "Not placed".

## House numbers (step 3 and 4), each from the house page

JLCPCB, https://jlcpcb.com/capabilities/pcb-capabilities
- Minimum trace width/space 0.10/0.10 mm (4/4 mil) for 1- and 2-layer, 0.09/0.09 mm (3.5/3.5 mil) multilayer: zone_width and copper_graphic 101600 (at most 2 layers), 88900 (more).
- Legend minimum line width 0.15 mm: silk_stroke 150000.
- Legend minimum text height 40 mil (1.0 mm): silk_text_height 1000000.
- Thickness tolerance at 1.0 mm and above plus/minus 10 percent (1.6 mm board ranges 1.44 to 1.76 mm): thickness_tolerance_percent 10.0.

PCBWay, https://www.pcbway.com/capabilities.html
- Outer layer minimum width/spacing 5/5 mil at 35 um copper: zone_width and copper_graphic 127000.
- Minimum character width (legend) 0.15 mm: silk_stroke 150000.
- Minimum character height (legend) 0.8 mm: silk_text_height 800000.
- Board thickness tolerance t at least 1.0 mm plus/minus 10 percent: thickness_tolerance_percent 10.0.

OSH Park, https://docs.oshpark.com/services/two-layer/ and https://docs.oshpark.com/services/four-layer/
- Trace width 6 mil (0.1524 mm) 2-layer, 5 mil (0.127 mm) 4-layer: zone_width and copper_graphic 152400 (2 layers), 127000 (more).
- Silkscreen minimum line width 5 mil (0.127 mm) recommended minimum: silk_stroke 127000.
- No minimum text height published: silk_text_height None, its row is skipped.
- No board thickness tolerance published; the stackups publish core tolerance plus/minus 6 mil on 60 mil and plus/minus 3.9 mil on 39 mil, both 10 percent: thickness_tolerance_percent 10.0.

## State

- Anchors found by name; line numbers moved (details in done/S4d.md).
- Proof tests first, then steps 1 to 4. Before-runs failed as expected on seat-router and seat-app2; after-runs pass on seat-eng and seat-app1 (quoted in done/S4d.md).
- Done: record written, commits c0a785517 to 03c105a0c on t3/S4d, not pushed.
