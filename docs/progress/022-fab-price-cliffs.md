# 022-fab-price-cliffs

Branch `022-fab-price-cliffs`, seat `seat-eng3`. Plan: section 8 of `docs/plans/2026-12-20-0.2.2.md` (outside the repo).

## What it does

`crates/engine/src/fab/cliffs.rs` finds each item that moves an order past a fab's standard price tier. Each finding is a `Cliff`: the kind, the exact item (text, item ids, position, layer), why it costs more, and what to change to drop back.

- Preflight: `fab::bundle::build` adds one `Price cliff: <kind>` warning row per kind (items named, reason, way back), or one `Price cliffs` pass row when nothing is past a tier. Rows reach the preflight sheet, the report JSON and `kelvin.export.fab` through the existing check list.
- `FABRICATION.md`: a `## Price cliffs` table (item, why, to drop back) when any cliff exists.
- Checks panel: after each DRC run the app lists the cliffs of the fab chosen for the project (`kelvin.fab.stackup` in the `.kicad_pro`) as warning markers on the Violations page (`crates/app/src/shell/checks/price_cliffs.rs`). A row selects its items and zooms to the position, like every other marker. The track spacing cliff needs a second DRC run, so it appears in preflight and `FABRICATION.md` only.
- Part import now stores `JLCPCB Class` (`Basic` or `Extended`, from the JLCPCB stock data) as a hidden symbol field. The extended-part cliff reads that field on the board footprint (`JLCPCB Class`, `JLC Class`, `LCSC Class`, `Part Type`, `Library Type`) and the part number from the `LCSC` field.

## Thresholds and sources (read 2026-12-20)

| House | Cliff | Threshold | Source |
| --- | --- | --- | --- |
| JLCPCB | via hole | drill under 0.2 mm, or 0.2 to 0.3 mm with a via pad under 0.45 mm, is quoted at the small-via price | https://jlcpcb.com/capabilities/pcb-capabilities ("0.1mm or 0.15mm hole size with any via diameter, and 0.2mm or 0.25mm hole size with via diameter less than 0.45mm, will cost more") |
| JLCPCB | plated pad hole | under 0.3 mm costs more than the standard hole | https://jlcpcb.com/help/article/In-what-cases-will-there-be-charged-extra (4. Small Size Holes: standard holes are 0.3 mm and up) |
| JLCPCB | track width, 4+ layers | 3.0 to 3.5 mil adds 20 % of the order (4 to 8 layers) or 30 % (10+). Flagged when a track is under 0.09 mm | same page, 14. Difficulty process |
| JLCPCB | board size | a single board of 102 x 102 mm or less has a special price; above it the regular board fee applies | same page, 7. Board Fee |
| JLCPCB | board length | 600 mm or longer adds $31.43 per design | same page, 14 |
| JLCPCB | board area | over 650 cm2 adds a fee per 50 cm2 | same page, 15. Large Board Fee |
| JLCPCB | hole count | over 150,000 drill holes per m2 adds a fee | same page, 9. Too Many Drilling Holes |
| JLCPCB | copper weight | default is 1 oz outer and 0.5 oz inner; other weights are order options | https://jlcpcb.com/capabilities/pcb-capabilities (finished copper) |
| JLCPCB | blind and buried vias | quoted as HDI | https://jlcpcb.com/capabilities/pcb-capabilities (HDI) |
| JLCPCB | via in pad | filled with epoxy and capped, extra process steps | https://jlcpcb.com/help/article/via-in-pad-pofv-guide |
| JLCPCB | extended part | $3 per extended component | https://jlcpcb.com/help/article/PCB-Assembly-FAQs (question 6) |
| PCBWay | hole | drills under 0.2 mm are subject to extra charges | https://www.pcbway.com/capabilities.html (Drill Sizes) |
| PCBWay | track width | normal process by finished copper, mil: outer 18 um 4/5, 35 um 5/6, 70 um 7/8, 105 um 10/12 (width/spacing); inner 18 um 4/4, 35 um 4/5, 70 um 6/8, 105 um 8/11. Below it is a medium difficulty process | same page, Advanced PCB Capabilities, rows 14 and 15 |
| PCBWay | track spacing | same table | same |
| PCBWay | copper weight | 0.5 to 4 oz is the normal process; above 4 oz is medium difficulty | same page, row 22 |
| PCBWay | blind and buried vias | HDI is listed as medium difficulty | same page, row 2 |
| PCBWay | via in pad | plug hole is its own process (row 23, plug hole) | same page |
| OSH Park | none | priced per area ($5 per in2 for 2 layers, $10 per in2 for 4 layers), no tier jump by feature; blind, buried and via-in-pad vias are not offered, and the existing hard-limit rows already fail them | https://docs.oshpark.com/services/two-layer/ , https://docs.oshpark.com/services/four-layer/ |

## Not done, with the reason

- PCBWay 100 x 100 mm board tier: no PCBWay page I could read states it, so there is no cliff for it.
- JLCPCB trace spacing: the 3.5 mil gap equals JLCPCB's own hard minimum (0.09 mm), which the existing `Copper spacing` row already fails.
- JLCPCB ENIG area over 30 %, small board delivery format, impedance control and board thickness fees: they need order choices Kelvin does not hold.
- Extended parts are found only for parts that carry a `JLCPCB Class` field: parts imported after this change do; older parts and parts from other libraries need the field added by hand.

## Evidence

All runs on `seat-eng3`, 2026-12-20, debug profile.

- `cargo te fab::`: 75 passed, 1 ignored (the ignored one is older). 14 new tests in `fab::cliffs::tests` and 1 in `fab::fabrication_md::tests`. `cargo te parts::`: 35 passed after the import field. `cargo test -p kelvin-app price_cliff`: 1 passed.
- Break checks (one changed line per test, all applied at once, restored): all 14 cliff tests and the app test failed; the FABRICATION.md test failed with its section guard removed (the eight-row cap was changed in the same run and is not seen failing on its own).
- Gates at the last commit: `cargo check --workspace --all-targets` finished, `xtask comments` 0, `dead-pub` 0, `dup-fn` 0, `swallow` 0, `test-bar` 0, `agent-text` ok, `theme-check` 0, size check 0 over.
- Demo corpus probe (`D:/kelvin/ref/kicad/demos`, every board, all three fabs; a throwaway test, not committed). CLEAN for every fab: complex_hierarchy, ecc83-pp, ecc83-pp_v2, RoyalBlue54L-NFC-Antenna, sonde xilinx (all 2 layers). OSH Park is clean on every demo. Each other flag names a real item, for example: pic_programmer, interf_u, microwave, multichannel 2L boards are past 102 mm (JLCPCB board size); StickHub 2L has 681 gaps of 0.15 mm (PCBWay wants 0.1524 mm); One-Air-Max 4L has 213 gaps under 6 mil (PCBWay); jetson 10L has 3258 vias with a 0.1 mm drill. Two probe findings fixed before the final commit: a board with no stackup of its own no longer gets a copper weight cliff (default KiCad copper is 1 oz everywhere), and a via whose drill comes from a net class (not on the board) is no longer a zero-drill hole.
- Real exports (`kelvin pcb fab`, copies of demos): pic_programmer for JLCPCB gives the `Price cliff: board size` row and a `## Price cliffs` table row `board outline 160.02 x 99.06 mm`; StickHub for PCBWay gives `Price cliff: track spacing`, 681 items with positions; One-Air-Max for JLCPCB gives `Price cliff: copper weight` (inner 1 oz), for PCBWay the spacing row (213). Files: `~/kelvin-build/022/fab-price-cliffs/e2e/`.
- Snapshot judged: `~/kelvin-build/022/fab-price-cliffs/checks-price-cliffs.png` (scene `checks-price-cliffs`: pic_programmer with JLCPCB chosen and a 0.15 mm via added). The Checks panel keeps its layout; the cliff is a warning row, selected, with the full text (item, reason, way back), the position and Zoom to issue. A cliff without an item (board size) shows as `Warning` with its position, and its text shows in the detail block when selected.

## Known limits

- The Checks panel rows read `Warning` plus the item text, because the cliff is listed as a generic warning marker (`GenericWarning`); a cliff with no item has no item text on its row.
- Track spacing for PCBWay is computed by a second DRC run (preflight and `FABRICATION.md` only).
- `JLCPCB Class` is read from the board footprint, so a board shows extended parts after the schematic is updated into the board with that field.
