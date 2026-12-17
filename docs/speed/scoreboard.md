# Speed scoreboard

- Date: 2026-12-17T13:32:42 (UTC)
- Source: HEAD `94b3c4699`
- Machine: 13th Gen Intel(R) Core(TM) i9-13900K, 32 logical processors
- Compiler processes at the start: 0 rustc.exe, 0 cargo.exe (0 of them runs this bench), 0 kelvin*.exe
- Runs per job and side: 3, median wall time; timeout 600 s; whole run took 70.7 min
- Full run: `TMP=C:/kelvin-build/tmp-bench TEMP=C:/kelvin-build/tmp-bench CARGO_TARGET_DIR=C:/kelvin-build/target-bench sh -c 'cargo build --profile perf -p kelvin-cli -p xtask && cargo xtask bench --runs 3 --timeout 600 --quiet-check'`
- Both programs used private settings with the same stock symbol and footprint tables.
- Kelvin: `perf` profile. KiCad: 10.0.8 `kicad-cli`, and KiCad's Python for the `phase` rows. Boards: copies on drive C.
- Kind: `process` = whole process (start, load, work, write) on both sides; `phase` = in-process timers on both sides; `derived` = KiCad's time is a difference of process times (see the notes).
- Each job and side runs once as a warm-up before the timed runs; the warm-up is not counted. A side whose warm-up times out has no timed runs and is marked as a timeout.
- Ratio = Kelvin / KiCad; under 1.0 means Kelvin is faster. Peak memory: peak working set of each side's process (`phase` rows: KiCad's Python process and Kelvin's xtask). Memory ratio = Kelvin / KiCad, for `process` rows.

| Job | Board | Kind | KiCad | Kelvin | Ratio | KiCad peak memory | Kelvin peak memory | Memory ratio |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| phase zone-fill | kit-dev-coldfire-xilinx_5213 | phase | 0.73 s | 0.31 s | 0.43 | 234 MiB | 87 MiB | n/a |
| phase zone-fill | pic_programmer | phase | 0.33 s | 0.13 s | 0.40 | 182 MiB | 43 MiB | n/a |
| phase connectivity | pic_programmer | phase | 9.22 ms | 3.41 ms | 0.37 | 182 MiB | 43 MiB | n/a |
| pcb export step | pic_programmer | process | 1.93 s | 0.71 s | 0.37 | 144 MiB | 139 MiB | 0.96 |
| pcb export dxf | kit-dev-coldfire-xilinx_5213 | process | 0.52 s | 0.19 s | 0.36 | 210 MiB | 59 MiB | 0.28 |
| phase board-load | pic_programmer | phase | 0.08 s | 0.03 s | 0.35 | 182 MiB | 43 MiB | n/a |
| sch export svg | pic_programmer | process | 0.37 s | 0.12 s | 0.34 | 163 MiB | 31 MiB | 0.19 |
| pcb render | kit-dev-coldfire-xilinx_5213 | process | 1.47 s | 0.48 s | 0.33 | 416 MiB | 190 MiB | 0.46 |
| pcb export dxf | video | process | 1.15 s | 0.38 s | 0.33 | 291 MiB | 91 MiB | 0.31 |
| pcb export dxf | pic_programmer | process | 0.36 s | 0.11 s | 0.31 | 168 MiB | 38 MiB | 0.23 |
| sch export svg | video | process | 0.87 s | 0.27 s | 0.31 | 256 MiB | 50 MiB | 0.20 |
| pcb export pdf | video | process | 1.07 s | 0.33 s | 0.31 | 282 MiB | 67 MiB | 0.24 |
| pcb render | video | process | 2.48 s | 0.75 s | 0.30 | 589 MiB | 297 MiB | 0.50 |
| phase zone-fill | video | phase | 2.33 s | 0.69 s | 0.30 | 299 MiB | 142 MiB | n/a |
| sch export svg | kit-dev-coldfire-xilinx_5213 | process | 0.50 s | 0.15 s | 0.29 | 195 MiB | 36 MiB | 0.18 |
| sch export svg | vme-wren | process | 4.74 s | 1.32 s | 0.28 | 964 MiB | 205 MiB | 0.21 |
| pcb upgrade --force | video | process | 1.03 s | 0.28 s | 0.28 | 281 MiB | 66 MiB | 0.24 |
| phase zone-fill | jetson-agx-thor-baseboard | phase | 11.27 s | 3.03 s | 0.27 | 916 MiB | 421 MiB | n/a |
| sch export pdf | jetson-agx-thor-baseboard | process | 3.21 s | 0.85 s | 0.27 | 682 MiB | 119 MiB | 0.17 |
| phase connectivity | kit-dev-coldfire-xilinx_5213 | phase | 0.05 s | 0.01 s | 0.26 | 234 MiB | 87 MiB | n/a |
| phase board-load | kit-dev-coldfire-xilinx_5213 | phase | 0.18 s | 0.05 s | 0.26 | 234 MiB | 87 MiB | n/a |
| pcb export pdf | kit-dev-coldfire-xilinx_5213 | process | 0.51 s | 0.13 s | 0.26 | 198 MiB | 43 MiB | 0.22 |
| sch export svg | jetson-agx-thor-baseboard | process | 3.56 s | 0.90 s | 0.25 | 678 MiB | 349 MiB | 0.52 |
| sch export svg | complex_hierarchy | process | 0.31 s | 0.08 s | 0.25 | 158 MiB | 28 MiB | 0.18 |
| pcb render | pic_programmer | process | 1.07 s | 0.27 s | 0.25 | 329 MiB | 88 MiB | 0.27 |
| pcb upgrade --force | kit-dev-coldfire-xilinx_5213 | process | 0.49 s | 0.12 s | 0.24 | 103 MiB | 37 MiB | 0.35 |
| phase board-load | video | phase | 0.66 s | 0.16 s | 0.24 | 299 MiB | 142 MiB | n/a |
| pcb export gerbers | pic_programmer | process | 0.41 s | 0.09 s | 0.22 | 177 MiB | 33 MiB | 0.18 |
| pcb export svg | video | process | 0.92 s | 0.20 s | 0.22 | 281 MiB | 66 MiB | 0.24 |
| phase connectivity | jetson-agx-thor-baseboard | phase | 0.38 s | 0.08 s | 0.22 | 916 MiB | 421 MiB | n/a |
| pcb drc --refill-zones | video | process | 5.02 s | 1.09 s | 0.22 | 2187 MiB | 135 MiB | 0.06 |
| pcb render | jetson-agx-thor-baseboard | process | 9.11 s | 1.98 s | 0.22 | 1149 MiB | 773 MiB | 0.67 |
| pcb export gerbers | video | process | 1.17 s | 0.25 s | 0.22 | 295 MiB | 66 MiB | 0.22 |
| pcb upgrade --force | pic_programmer | process | 0.29 s | 0.06 s | 0.21 | 62 MiB | 22 MiB | 0.36 |
| pcb export gerbers | kit-dev-coldfire-xilinx_5213 | process | 0.57 s | 0.12 s | 0.21 | 212 MiB | 51 MiB | 0.24 |
| pcb export svg | kit-dev-coldfire-xilinx_5213 | process | 0.44 s | 0.09 s | 0.21 | 197 MiB | 43 MiB | 0.22 |
| sch export bom | vme-wren | process | 3.96 s | 0.83 s | 0.21 | 977 MiB | 176 MiB | 0.18 |
| pcb upgrade --force | jetson-agx-thor-baseboard | process | 7.89 s | 1.58 s | 0.20 | 786 MiB | 308 MiB | 0.39 |
| pcb drc --refill-zones | kit-dev-coldfire-xilinx_5213 | process | 2.47 s | 0.49 s | 0.20 | 2142 MiB | 84 MiB | 0.04 |
| sch export netlist | vme-wren | process | 3.45 s | 0.68 s | 0.20 | 1065 MiB | 175 MiB | 0.16 |
| phase connectivity | vme-wren | phase | 0.50 s | 0.10 s | 0.20 | 1166 MiB | 702 MiB | n/a |
| sch export netlist | jetson-agx-thor-baseboard | process | 1.87 s | 0.36 s | 0.19 | 717 MiB | 97 MiB | 0.14 |
| phase connectivity | video | phase | 0.15 s | 0.03 s | 0.19 | 299 MiB | 142 MiB | n/a |
| pcb render | vme-wren | process | 17.75 s | 3.30 s | 0.19 | 1888 MiB | 1159 MiB | 0.61 |
| pcb export pdf | pic_programmer | process | 0.35 s | 0.06 s | 0.18 | 163 MiB | 31 MiB | 0.19 |
| sch export pdf | kit-dev-coldfire-xilinx_5213 | process | 0.69 s | 0.12 s | 0.18 | 196 MiB | 37 MiB | 0.19 |
| sch export pdf | vme-wren | process | 5.32 s | 0.92 s | 0.17 | 963 MiB | 178 MiB | 0.18 |
| pcb export svg | pic_programmer | process | 0.35 s | 0.06 s | 0.17 | 163 MiB | 30 MiB | 0.18 |
| sch export netlist | video | process | 0.65 s | 0.11 s | 0.17 | 261 MiB | 43 MiB | 0.16 |
| sch export bom | jetson-agx-thor-baseboard | process | 1.93 s | 0.32 s | 0.17 | 681 MiB | 92 MiB | 0.13 |
| sch export pdf | video | process | 1.03 s | 0.17 s | 0.16 | 257 MiB | 47 MiB | 0.18 |
| pcb export step | kit-dev-coldfire-xilinx_5213 | process | 6.95 s | 1.10 s | 0.16 | 269 MiB | 210 MiB | 0.78 |
| sch export bom | pic_programmer | process | 0.28 s | 0.04 s | 0.15 | 162 MiB | 24 MiB | 0.15 |
| sch export bom | kit-dev-coldfire-xilinx_5213 | process | 0.36 s | 0.05 s | 0.14 | 194 MiB | 29 MiB | 0.15 |
| sch export netlist | kit-dev-coldfire-xilinx_5213 | process | 0.41 s | 0.06 s | 0.14 | 197 MiB | 30 MiB | 0.15 |
| pcb upgrade --force | vme-wren | process | 12.77 s | 1.75 s | 0.14 | 840 MiB | 337 MiB | 0.40 |
| pcb export dxf | jetson-agx-thor-baseboard | process | 6.12 s | 0.81 s | 0.13 | 623 MiB | 227 MiB | 0.36 |
| phase sch-load | kit-dev-coldfire-xilinx_5213 | derived | 0.23 s | 0.03 s | 0.13 | n/a | 31 MiB | n/a |
| sch export bom | video | process | 0.63 s | 0.08 s | 0.13 | 256 MiB | 40 MiB | 0.16 |
| sch export pdf | pic_programmer | process | 0.57 s | 0.07 s | 0.13 | 164 MiB | 32 MiB | 0.20 |
| sch export pdf | complex_hierarchy | process | 0.44 s | 0.06 s | 0.13 | 159 MiB | 29 MiB | 0.18 |
| phase sch-load | pic_programmer | derived | 0.15 s | 0.02 s | 0.13 | n/a | 26 MiB | n/a |
| pcb drc --refill-zones | pic_programmer | process | 1.83 s | 0.23 s | 0.13 | 2059 MiB | 45 MiB | 0.02 |
| pcb export pdf | jetson-agx-thor-baseboard | process | 5.75 s | 0.70 s | 0.12 | 597 MiB | 218 MiB | 0.37 |
| phase sch-load | complex_hierarchy | derived | 0.10 s | 0.01 s | 0.12 | n/a | 24 MiB | n/a |
| sch export netlist | complex_hierarchy | process | 0.26 s | 0.03 s | 0.12 | 159 MiB | 23 MiB | 0.15 |
| phase sch-load | video | derived | 0.41 s | 0.05 s | 0.12 | n/a | 43 MiB | n/a |
| sch export netlist | pic_programmer | process | 0.30 s | 0.03 s | 0.11 | 164 MiB | 24 MiB | 0.15 |
| pcb drc | video | process | 2.54 s | 0.28 s | 0.11 | 2086 MiB | 77 MiB | 0.04 |
| phase zone-fill | vme-wren | phase | 46.37 s | 5.12 s | 0.11 | 1166 MiB | 702 MiB | n/a |
| pcb export dxf | vme-wren | process | 11.92 s | 1.23 s | 0.10 | 734 MiB | 343 MiB | 0.47 |
| sch export bom | complex_hierarchy | process | 0.30 s | 0.03 s | 0.10 | 158 MiB | 23 MiB | 0.15 |
| pcb export step | jetson-agx-thor-baseboard | process | 6.06 s | 0.59 s | 0.10 | 624 MiB | 222 MiB | 0.36 |
| pcb export svg | jetson-agx-thor-baseboard | process | 5.69 s | 0.52 s | 0.09 | 596 MiB | 223 MiB | 0.37 |
| pcb drc --refill-zones | jetson-agx-thor-baseboard | process | 53.20 s | 4.80 s | 0.09 | 2449 MiB | 429 MiB | 0.18 |
| phase sch-load | jetson-agx-thor-baseboard | derived | 2.07 s | 0.18 s | 0.09 | n/a | 93 MiB | n/a |
| sch upgrade (load only) | pic_programmer | process | 0.30 s | 0.03 s | 0.09 | 169 MiB | 14 MiB | 0.08 |
| pcb export gerbers | vme-wren | process | 13.30 s | 1.17 s | 0.09 | 699 MiB | 317 MiB | 0.45 |
| phase drc | video | derived | 1.73 s | 0.15 s | 0.09 | n/a | 142 MiB | n/a |
| pcb export drill | pic_programmer | process | 0.25 s | 0.02 s | 0.08 | 60 MiB | 14 MiB | 0.24 |
| pcb export odb | pic_programmer | process | 0.90 s | 0.08 s | 0.08 | 189 MiB | 41 MiB | 0.22 |
| sch upgrade --force | pic_programmer | process | 0.31 s | 0.03 s | 0.08 | 170 MiB | 14 MiB | 0.08 |
| pcb export pdf | vme-wren | process | 11.89 s | 0.98 s | 0.08 | 709 MiB | 333 MiB | 0.47 |
| phase sch-load | vme-wren | derived | 3.92 s | 0.32 s | 0.08 | n/a | 176 MiB | n/a |
| pcb export odb | video | process | 3.32 s | 0.27 s | 0.08 | 299 MiB | 69 MiB | 0.23 |
| pcb export pos | pic_programmer | process | 0.24 s | 0.02 s | 0.08 | 60 MiB | 14 MiB | 0.24 |
| sch upgrade (load only) | kit-dev-coldfire-xilinx_5213 | process | 0.37 s | 0.03 s | 0.08 | 194 MiB | 17 MiB | 0.09 |
| pcb export gerbers | jetson-agx-thor-baseboard | process | 11.58 s | 0.91 s | 0.08 | 595 MiB | 220 MiB | 0.37 |
| sch upgrade --force | complex_hierarchy | process | 0.27 s | 0.02 s | 0.08 | 161 MiB | 13 MiB | 0.08 |
| sch upgrade --force | kit-dev-coldfire-xilinx_5213 | process | 0.43 s | 0.03 s | 0.08 | 210 MiB | 17 MiB | 0.08 |
| pcb export odb | kit-dev-coldfire-xilinx_5213 | process | 1.99 s | 0.14 s | 0.07 | 221 MiB | 54 MiB | 0.24 |
| start (version) | - | process | 0.15 s | 0.01 s | 0.07 | 34 MiB | 10 MiB | 0.28 |
| pcb export pos | kit-dev-coldfire-xilinx_5213 | process | 0.39 s | 0.03 s | 0.07 | 96 MiB | 18 MiB | 0.19 |
| pcb export step | vme-wren | process | 29.56 s | 2.03 s | 0.07 | 1000 MiB | 375 MiB | 0.38 |
| phase board-load | jetson-agx-thor-baseboard | phase | 5.36 s | 0.37 s | 0.07 | 916 MiB | 421 MiB | n/a |
| pcb export svg | vme-wren | process | 11.18 s | 0.73 s | 0.07 | 694 MiB | 341 MiB | 0.49 |
| pcb export drill | kit-dev-coldfire-xilinx_5213 | process | 0.39 s | 0.02 s | 0.06 | 96 MiB | 18 MiB | 0.19 |
| pcb drc --refill-zones | vme-wren | process | 136.32 s | 8.34 s | 0.06 | 2662 MiB | 684 MiB | 0.26 |
| pcb drc | kit-dev-coldfire-xilinx_5213 | process | 1.76 s | 0.11 s | 0.06 | 2054 MiB | 56 MiB | 0.03 |
| sch upgrade (load only) | complex_hierarchy | process | 0.25 s | 0.02 s | 0.06 | 157 MiB | 13 MiB | 0.08 |
| phase board-load | vme-wren | phase | 10.68 s | 0.64 s | 0.06 | 1166 MiB | 702 MiB | n/a |
| pcb export ipc2581 | pic_programmer | process | 1.73 s | 0.09 s | 0.05 | 179 MiB | 31 MiB | 0.17 |
| sch erc | jetson-agx-thor-baseboard | process | 5.83 s | 0.32 s | 0.05 | 2267 MiB | 93 MiB | 0.04 |
| pcb export pos | video | process | 0.90 s | 0.05 s | 0.05 | 277 MiB | 25 MiB | 0.09 |
| pcb drc | vme-wren | process | 53.48 s | 2.68 s | 0.05 | 2601 MiB | 545 MiB | 0.21 |
| pcb drc | pic_programmer | process | 1.47 s | 0.07 s | 0.05 | 2068 MiB | 40 MiB | 0.02 |
| sch upgrade --force | video | process | 0.69 s | 0.03 s | 0.05 | 285 MiB | 27 MiB | 0.10 |
| sch upgrade (load only) | video | process | 0.56 s | 0.03 s | 0.05 | 254 MiB | 27 MiB | 0.11 |
| sch erc | vme-wren | process | 10.70 s | 0.51 s | 0.05 | 2479 MiB | 175 MiB | 0.07 |
| phase drc | vme-wren | derived | 42.65 s | 2.05 s | 0.05 | n/a | 702 MiB | n/a |
| pcb drc | jetson-agx-thor-baseboard | process | 29.00 s | 1.39 s | 0.05 | 2493 MiB | 399 MiB | 0.16 |
| sch erc | video | process | 2.84 s | 0.13 s | 0.05 | 2024 MiB | 43 MiB | 0.02 |
| phase drc | jetson-agx-thor-baseboard | derived | 23.49 s | 1.06 s | 0.04 | n/a | 421 MiB | n/a |
| sch upgrade (load only) | vme-wren | process | 4.07 s | 0.17 s | 0.04 | 1234 MiB | 107 MiB | 0.09 |
| pcb export drill | video | process | 0.91 s | 0.04 s | 0.04 | 280 MiB | 25 MiB | 0.09 |
| sch upgrade --force | vme-wren | process | 3.94 s | 0.16 s | 0.04 | 1235 MiB | 108 MiB | 0.09 |
| pcb export odb | vme-wren | process | 24.76 s | 0.99 s | 0.04 | 848 MiB | 333 MiB | 0.39 |
| sch upgrade (load only) | jetson-agx-thor-baseboard | process | 2.22 s | 0.09 s | 0.04 | 1011 MiB | 88 MiB | 0.09 |
| sch upgrade --force | jetson-agx-thor-baseboard | process | 2.31 s | 0.09 s | 0.04 | 1012 MiB | 89 MiB | 0.09 |
| pcb export ipc2581 | video | process | 10.19 s | 0.38 s | 0.04 | 329 MiB | 65 MiB | 0.20 |
| phase drc | kit-dev-coldfire-xilinx_5213 | derived | 1.43 s | 0.05 s | 0.04 | n/a | 87 MiB | n/a |
| pcb export ipc2581 | kit-dev-coldfire-xilinx_5213 | process | 5.42 s | 0.18 s | 0.03 | 255 MiB | 47 MiB | 0.18 |
| pcb export odb | jetson-agx-thor-baseboard | process | 28.83 s | 0.94 s | 0.03 | 1165 MiB | 280 MiB | 0.24 |
| pcb export pos | jetson-agx-thor-baseboard | process | 5.44 s | 0.17 s | 0.03 | 589 MiB | 176 MiB | 0.30 |
| pcb export drill | jetson-agx-thor-baseboard | process | 5.30 s | 0.16 s | 0.03 | 594 MiB | 179 MiB | 0.30 |
| phase drc | pic_programmer | derived | 1.24 s | 0.03 s | 0.03 | n/a | 43 MiB | n/a |
| pcb export ipc2581 | vme-wren | process | 68.72 s | 1.73 s | 0.03 | 1307 MiB | 338 MiB | 0.26 |
| sch erc | kit-dev-coldfire-xilinx_5213 | process | 2.65 s | 0.07 s | 0.02 | 1969 MiB | 31 MiB | 0.02 |
| pcb export pos | vme-wren | process | 11.25 s | 0.25 s | 0.02 | 699 MiB | 180 MiB | 0.26 |
| pcb export drill | vme-wren | process | 11.11 s | 0.23 s | 0.02 | 694 MiB | 180 MiB | 0.26 |
| sch erc | pic_programmer | process | 2.37 s | 0.04 s | 0.02 | 1842 MiB | 26 MiB | 0.01 |
| phase erc | vme-wren | derived | 6.63 s | 0.12 s | 0.02 | n/a | 176 MiB | n/a |
| phase erc | video | derived | 2.28 s | 0.04 s | 0.02 | n/a | 43 MiB | n/a |
| phase erc | jetson-agx-thor-baseboard | derived | 3.62 s | 0.06 s | 0.02 | n/a | 93 MiB | n/a |
| sch erc | complex_hierarchy | process | 2.20 s | 0.04 s | 0.02 | 1821 MiB | 24 MiB | 0.01 |
| phase erc | kit-dev-coldfire-xilinx_5213 | derived | 2.28 s | 0.02 s | 0.01 | n/a | 31 MiB | n/a |
| phase erc | pic_programmer | derived | 2.07 s | 9.72 ms | 0.00 | n/a | 26 MiB | n/a |
| phase erc | complex_hierarchy | derived | 1.95 s | 6.69 ms | 0.00 | n/a | 24 MiB | n/a |
| pcb export ipc2581 | jetson-agx-thor-baseboard | process | timeout | 2.98 s | n/a | n/a | 340 MiB | n/a |
| pcb export step | video | process | exit 2 | 1.35 s | n/a | n/a | 223 MiB | n/a |

## Five worst ratios

1. phase zone-fill on kit-dev-coldfire-xilinx_5213: 0.43 (KiCad 0.73 s, Kelvin 0.31 s)
1. phase zone-fill on pic_programmer: 0.40 (KiCad 0.33 s, Kelvin 0.13 s)
1. phase connectivity on pic_programmer: 0.37 (KiCad 9.22 ms, Kelvin 3.41 ms)
1. pcb export step on pic_programmer: 0.37 (KiCad 1.93 s, Kelvin 0.71 s)
1. pcb export dxf on kit-dev-coldfire-xilinx_5213: 0.36 (KiCad 0.52 s, Kelvin 0.19 s)

## Five largest Kelvin times

1. pcb drc --refill-zones on vme-wren: 8.34 s (KiCad 136.32 s)
1. phase zone-fill on vme-wren: 5.12 s (KiCad 46.37 s)
1. pcb drc --refill-zones on jetson-agx-thor-baseboard: 4.80 s (KiCad 53.20 s)
1. pcb render on vme-wren: 3.30 s (KiCad 17.75 s)
1. phase zone-fill on jetson-agx-thor-baseboard: 3.03 s (KiCad 11.27 s)

## Work checks

Rows where the two sides report different output counts (files, report items, zones, fill outlines):

- pcb export ipc2581 on jetson-agx-thor-baseboard: files: KiCad 0, Kelvin 1

## Notes on derived rows

- phase sch-load: KiCad: `sch upgrade` without `--force` (load and connection graph, no save) minus `start (version)`; Kelvin: load plus connection graph
- phase drc: KiCad: `pcb drc` process time minus `start (version)` minus the Python `LoadBoard` time; `pcbnew.WriteDRCReport` asserts in `Pgm()` outside the GUI
- phase erc: KiCad: `sch erc` minus `sch upgrade` without `--force`; Kelvin: the ERC tests after the connection graph
