# Router integration, 13 December

This record covers the candidate in kelvin-wt/base. The package records give the individual measurements. The Windows logs below live under ~/kelvin-build/release-exec/studio/. A shared machine can establish correctness. Its speed measurements are provisional.

## Evidence

- The joined engine ran 109 tests, the app 23 and xtask 26. All passed, with 16 engine and five app tests ignored. Nine source checks passed. Suppressing the request for a frame after a preview broke the scene. Restoring it made the preview visible. See pc-router-join.log and done/R1-S11b.md.
- dc9330e9f passed 18 focused tests and all three repair and Undo checks. The 0.5 mm PIC and Sonde moves retained 95.745% and 95.261% of copper. The 2 mm PIC move routed cleanly but retained 94.149%, below the 95% target. The 2 mm Sonde move refused to replace the removed copper. See pc-proof-joined.log and route/combined-dc9330e9f.jsonl.
- c41dd483b produced matching result hashes and byte-identical saved boards on two runs each. Independent KiCad checks recorded no new DRC errors, no edits to original copper and no false claims of completion in any of the six runs. See pc-router-safety.log and route/determinism-c41dd483b.jsonl.

| Board | Connections made | Result hash |
| --- | ---: | --- |
| ECC83 | 14/14 | d076d19a3c2f3a38 |
| Sonde | 48/48 | e3ffad54f9fbeba2 |
| PIC programmer | 85/86 | 719e25cb645cc127 |

The saved PIC board has one open connection on /VPP/MCLR. A candidate cut the ground zone. KiCad identified the two remaining bottom-layer components. The rejected candidate is absent from the saved board. The evidence does not establish which part of it caused the cut.

## Integration decisions

The Byte0 stage B target is exactly six of nine. A decimal threshold of 0.667 requires seven. I approved the change to 0.6666666666666666 to match the package. No previous passing result was reset.

The 049d6d447 power changes are newer than the repeat runs. Keep their results separate. The S5b check found ten of ten StickHub supply paths, one comparable loop, ten opens and one width pass in four. The full stage measurements and quiet timing checks remain open. No approval to publish or to run the paid agent campaign follows from these measurements.
