# R1-S9b Manufacturing margins and via placement
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commit: a66ff021c
Files changed: 13, led by pcb_route_auto/dfm, pcb_route_field, pcb_route_auto/power, router_bench/score and router-targets.tsv.
Steps done: initial implementation of clearance shifts, short necks, keepout costs, via movement, metrics and ledger. Open: test mutations, engine versus scorer gaps, timing and board results.
Anchors: field and site choice charge six steps for silk and eight for mounting holes. The via trial moves both legs and keeps the pad and connector bans. The short entry uses the same cut function as power routing. The margin index uses pad polygons and copper radii by layer.
Ran: no proof on this code yet. The active PC binary predates it.
Tests added: three cases awaiting mutation proof. Further checks needed for via relocation and foreign fills.
Scenes: none.
Deviations: margin edits apply only to interior segments. Candidates are sorted by gap within one entry. The ledger compares the p10 difference with zero. ECC83 has zero designer vias so its existing zero-via count gate applies. Pic and sonde also have via ratio gates.
Unsure about: cost on large boards, coverage of mixed-width branches, and geometry of entries to small parts.
Lead's verdict: open.

ff3b3f9e2 adds tried, applied, undone and median ratios before and after on eligible nets. Protects other connections at a via and pads approached by a margin edit. No result yet.
b8898d50f. Margin step, split, silk penalty and pad ban mutations failed in r2-dfm-red.log and r2-dfm-guards-red.log. Restored r2-dfm-guards-green.log passed 28/28. The silk via moved both legs to the nearest 0.1 mm grid site. The pad centre remained forbidden.

b8898d50f default ECC83 / Sonde / Pic. Margin applied/tried 1/1, 9/23, 31/63. Reverted 0 / 14 / 32. Eligible median before 3 / 3 / 1.868 and after 3 on all. Board p10 versus designer still misses at -0.215 / -0.969 / -1.342. Vias 0 / 1 / 0, zero in pads or on silk, zero tombstones.
4aa182d6f after perpendicular branch repair. Margin p10 change Sonde -0.984, Pic -1.331 still miss. No added KiCad DRC.
f61552bc5 route-bench --probe margin --board sonde. 200 seed-1 tracks at reach 762000 nm. Engine and scorer max difference 0.436 nm, zero over 1000 nm. PC 11882 centre-distance mutation gave 62 mismatches and 317500.277 nm max. Restored optimized probe in PC 55690. This proves the gap calculation only. The p10 gate stays red.
Private controls, undone / tried. Margin Pic 4aa182d6f 33/64, Sonde fd9b88c8f 18/24, StickHub fd9b88c8f full 47/67 and power 4/15, OnAir power f61552bc5 7/8. Clearance violations account for 27, 11, 31, 2 and 4 respectively. Small parts StickHub full 0/1 and power 0/1, OnAir power 2/15.
OnAir power undid 20/20 keepout moves including 13 shorts. Three vias still on silk. StickHub full three on silk and power one. No via near a mounting hole in these five records. Whole StickHub p10 change +0.0538, Sonde -0.9840, Pic -1.3312. Width and margin targets remain open.
1f8c42ddd. PC 89148 r2-contact-red.log. Endpoint-only detection allowed a 0.1 mm move that would lose a third trace touching the annulus by 0.01 mm. Returning on the first unpaired component missed the 0.5 mm neck at the opposite end. PC 13287 r2-contact-green.log restored 15/15 DFM and power cases. No claims about the earlier optimized board results.

Root at cfdd4b277. The original failed the new local-bend case. The proposed via shift passed that case and 15 others. On 95eb0e92c, the optimized four-thread comparison returned identical copper on both power rows. Four vias still crossed silk on StickHub and five on One-Air-Max. Left this experiment out. See studio/pc-dfm-diagnostic.log, pc-dfm-boards.log and route/dfm-ab.jsonl.
The plane via cost trial at 87e0c6fe2 caught two deliberate breaks and passed 31/31 restored tests. Two runs each on StickHub and One-Air-Max reproduced the control files exactly, including four and five silkscreen conflicts. Rejected. See studio/pc-silk-boards.log.
fdc4fb32e. The lower tenth of clearance ratios fell on PIC from 1.130 to 1.095, Sonde 1.107 to 1.063 and StickHub power 1.058 to 1.000. Candidate e19c22634 slides both ends of the middle segment along the adjacent legs. Three deliberate breaks failed the new test and all 18 passed after restoration. See studio/pc-margin.log. See studio/route/margin. PIC and Sonde lower tenths recovered to 1.160 and 1.112. Both remain below designer values. StickHub power fell from 1.058 to 1.023 and OnAir power from 1.347 to 1.326. Both pass KiCad with the same silk and tombstone counts as the controls. Silk and margin targets remain open.
