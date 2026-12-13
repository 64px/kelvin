# R1-S9a Direction, track shapes and via bridges
Lane: R-2   Model: Astra 6.3   Branch: int/R-2   Commits: 93ab15cca, 4406ec001, a66ff021c
Files changed: pcb_route_auto.rs, pcb_route_auto/dfm.rs and its acute, straighten and vias modules. Benchmark switches in router_bench and pcb_route_auto_job.
Steps done: baseline and experiment switches. Initial pass runner, geometry candidates and checks in code. Open: sweep, proofs, timing, determinism and sign-off.
Anchors: the runner only changes ungrouped new copper in a single connection. It excludes modified copper, length and skew nets, pairs, protected nets, drops and arrays. Each trial needs a local check, then the batch must pass whole-board verification and read-back. Cancellation discards a trial.
Ran: no geometry build yet. The f402e19b8 optimized PC batch precedes these changes.
Tests added: pending mutation and restored runs, including an 85 degree corner, a keepout via and bridge removal.
Scenes: none. No GUI or snapshots in this assignment.
Deviations: the specified 10 by 6 mm path grows from 12.4853 to 15.1213 mm with the 1.5 mm miter. It cannot pass 1.05 times original length. Use this as the rejection case and 10 by 1.5 mm as the acceptable case. Production direction factor remains 1.0 until the written sweep passes.
Unsure about: the bridge trial moves the existing path to the opposite layer. It cannot find a detour around an obstacle. Branch and length protection need corpus proof. No stage verdict.
Lead's verdict: open.

ff3b3f9e2 measures bends by the score's 0.5 to 179.5 degree rule. Subdividing a collinear run does not make it a candidate. Tests pending.
b8898d50f. r2-dfm-red.log exposed the length, bevel, branch and bridge mutations. For shortcut rollback, an unanchored track could inherit the crossing via's net. Anchoring the source to an A pad and making the B via free reproduces the actual short. Removing the window rejection then failed in r2-dfm-guards-red.log. Restored r2-dfm-guards-green.log passed 28/28.

b8898d50f private KiCad, ECC83 / Sonde / Pic, default versus intent disabled. Both left 0 / 2 / 1 open with zero new DRC and overclaims. Default bend ratios 0.628 / 0.625 / 0.873, acute joins 1 / 4 / 11, self crossings all zero. Straighten applied/tried 0/2, 1/18, 1/42. Acute applied/tried 0/0, 2/4, 12/21. Failed edits reverted. Saved copper shows acute joins at fixed shared pads across separate entries.
ba8e8312c shared-pad repair. Acute joins 0 / 1 / 3. Bend ratios 0.651 / 0.625 / 0.884. Courtyard diagonal ratios 0.247 / 1.763 / 3.154. Same completion, zero added DRC. Sonde and Pic retain one collinear overlap each. Pic also retains two 45 degree angles. The 250 µm mutation failed, restored 12/12. Scratch r2-junction-red.log and r2-junction-green.log.
e9aad1637 trims a collinear overlap only with equal width and no arc. Changing the width guard made the wide segment lose copper in r2-b7-red.log. Restored 32/32 r2-b7-restored.log. Manufacturing checks use the verified fill only on an exact track match. The final refill and full checks remain mandatory. Board proof pending.
8697a6f0a private ECC83 twice, Sonde and Pic. Left 0 / 2 / 1 open, zero new DRC and overclaims. Acute joins 0 / 1 / 1. Sonde U1A-O and Pic VCC_PIC both start a diagonal from a short redundant segment on a longer trunk. Trimming alone would expose a 45 degree junction.
3e613b77c. Replace the redundant stub and its following diagonal with a perpendicular contact on the retained trunk, then a shortened diagonal. Only this trunk and contact are exempted from the crossing check. The 250 µm mutation produced x=101.25 mm rather than 101.5. Restored hand case and DFM group passed in r2-tee-green.log.
4aa182d6f private Sonde and Pic. Both now zero acute, zero new DRC and overclaims. Open 48 to 2 and 86 to 1. Bend ratios 0.625 and 0.891. Courtyard ratios 1.763 and 3.178 still miss. ECC83 previously zero.
f61552bc5 PC 39427. All 32 private trials complete. See docs/progress/router-risk-experiments.md for the full table. Each axis above 1.0 lost a StickHub J1 connection. Turn 1.25 alone saved 3 of 396 bends with no completion change. Keep both at 1.0 under the 10% rule. No new DRC, existing edits or overclaims. DFM disabled for this experiment.
