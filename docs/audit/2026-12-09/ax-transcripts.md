# Three real jobs with a real agent (orchestrator's reading, 2026-12-09)

Setup: Claude Sonnet 5.5 in Claude Code, headless, with Kelvin's default MCP surface (`open`, `do`, `render`, `search`) installed by `kelvin ax setup --install claude-code`, plus Bash, Read, Write, Edit. No hints beyond the job text. Release binary of commit `98a8c364c`. Transcripts: `~/kelvin-build/audit/ax-runs/<job>/transcript.jsonl`; summariser: `ax-runs/analyze.py <job> --calls --final`; prompts: `<job>/prompt.txt`; work products: `<job>/work/`.

| Job | Task | Time | Cost | Tool calls | Kelvin calls | Shell calls | Tool errors | Result checked by me |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| j1 | Design "sensor-node" from a text spec (ESP32-C3, USB-C power, LDO, SHT31, buttons, LED, header) to fab files | 598 s | $1.88 | 97 | 77 | 20 | 8 | KiCad 10.0.7: DRC 0 errors, 0 unconnected; 27 `lib_footprint_issues` and 3 parity warnings; ERC 56 warnings (`lib_symbol_issues`, `footprint_link_issues`), which the agent reported as "ERC: 0 warnings". Picture: `j1/board.png` |
| j2 | Route `pic_programmer` with all 376 tracks and vias stripped | 176 s | $0.53 | 38 | 38 | 0 | 1 | KiCad 10.0.7: 0 violations, 0 unconnected, 0 parity (41 `lib_footprint_issues` warnings that are in the original too). Picture: `j2/routed-board.png` |
| j3 | Review `cm5_minima` for fab readiness, write `review.md` with pictures | 649 s | $2.04 | 58 | 33 | 17 | 1 | 18 findings, 4 blocking, 3 annotated pictures the agent drew itself |

All three finished. That is the good news and it is real: an agent with four tools designed, routed and reviewed boards that KiCad's own DRC accepts. What follows is where Kelvin made the agent work harder than it had to, and each item is a change to make.

## AXT-01 No way to start a project from nothing (S1)
j1, calls 12 to 15. `project.create` failed (`do` with a `path` to a schematic that does not exist yet). The agent wrote `sensor-node.kicad_sch` and `sensor-node.kicad_pro` by hand with a shell heredoc, copying the header from a KiCad template it found in `/Applications/KiCad`. The project therefore has no `sym-lib-table` and no `fp-lib-table`, and KiCad reports 56 library warnings on it. Fix: `open {path, create: true}` or a `new` verb that writes a correct empty project (pro, sch, pcb, both library tables, a drawing sheet) and returns it open.

## AXT-02 The agent went to KiCad's install to learn pins (S1)
j1, calls 4 to 9, 29, 37, 38: twelve shell calls that grep `/Applications/KiCad/KiCad.app/Contents/SharedSupport/symbols/*.kicad_sym` and footprints for pin names, pad numbers and the "PCB Edge" line of a connector. Kelvin has the libraries loaded and never offered them: `search` returns commands, not parts. Fix: a library query in the default surface (`kelvin.lib.find("ESP32-C3")`, returning symbol, pins with names, numbers and electrical types, the default footprint, the footprint's pads and courtyard), and say so in the instructions. Without KiCad installed beside it the agent could not have done this job.

## AXT-03 `search` is the discovery path and it is expensive (S2)
j1: 9 `search` calls, 19 KB of results; the first two returned "454 matches, showing 30" and "446 matches, showing 40" at 4 to 5 KB each. The agent then asked for single commands by exact name (`symbol.place`, `label.add`, `board.autoroute`, `net_classes.merge`, `board.edit_zone`) to get their arguments. Fix: ranked search that returns the top 5 with argument signatures; task-shaped entry points ("to place parts: …") instead of a keyword match over 1,000 commands; the handful of creation verbs documented in the always-on text.

## AXT-04 The same wrong argument twice, in two jobs (S2)
`board.add_track` has no `net` argument; j1 call 74 and j2 call 14 both passed one and failed. `board.route` has no `waypoints` (j2 call 30). `symbol.assign_footprints` takes a list of `{reference, footprint}`, the agent passed a map (j1 call 41). When two independent agents guess the same argument, the argument should exist: accept `net` on `board.add_track` (and check it against what the track touches), accept waypoints on `board.route`.

## AXT-05 Raw numbers are nanometres in one place and millimetres in the next (S2)
j2 call 17: `board.route {to:[151.3, 97.7]}` was taken as nanometres, the call reported `applied: true` with only a zone refill, and nothing was routed. The agent found out by reading the next result. `find` returns millimetres; `apply` takes nanometres unless wrapped in `mm()`. Fix: one unit at the surface (millimetres as plain numbers), or reject a coordinate that is off the board with "did you mean mm(…)".

## AXT-06 Net names come back escaped (S2)
j2 calls 20 to 23: the net is `/VPP/MCLR`; `find` knows it only as `/VPP{slash}MCLR`. The agent's first query by the real name returned "no pad matches", and it needed a wildcard search to learn the escaped form. Fix: unescape at the surface in both directions.

## AXT-07 `board.autoroute` says "applied" and does not say what it left open (S1)
j2 call 1: the result is `applied: true, added: segment 284`. The six open connections appear only because the agent ran `kelvin.drc()` in the same script. Fix: the result lists routed, failed (with the reason per connection and the nearest blocker), time, vias, length. Same for `board.route`: its failure text is good ("stops at [148.807, 97.79] mm, blocked by pad JP1.1 (net VCC)") and should be the model.

## AXT-08 Autorouter faults seen in the job (router track)
A bottom-side SMD pad (JP1.2) is approached on the top layer and never reached: three of the six open connections. A 0.18 mm stub of VCC is left unconnected to its own net. The result is DRC-clean and tangled: long diagonals, tracks through the middle of footprints' pin rows, detours around the board edge (see the picture). The agent's own summary: "A few routes are longer than a human would draw."

## AXT-09 Every edit refills the zone and repeats boilerplate (S3)
Nearly every `do` result in j1 and j2 carries `modified: zone: 1` and the line `not_written_yet: "…; do {save: true} writes the change"`. The refill costs engine time on each call (j2: 1.6 to 5.4 s on routing calls) and the line costs tokens 60 times. Fix: refill once at save or on demand; say "unsaved" once per turn or as a one-word flag.

## AXT-10 Save refused, then forced (S2)
j1 calls 87, 88: `save: true` answered "the design rules changed too. Nothing was written; fix what is named, or leave it unsaved"; the agent retried with `verify: "none"` and it saved. A guard the agent passes by adding a flag protects nothing and teaches the flag. Fix: say exactly what differs and how to accept it on purpose (`accept: ["rules"]`), and never leave "none" as the obvious next move.

## AXT-11 The agent edited the board file with `sed` (S2)
j1 calls 89 to 91: to move the board outline it rewrote the `gr_poly` in `sensor-node.kicad_pcb` with `sed -i` and reopened with `discard: true`. There was no command it could find to change an existing outline. Fix: outline as a first-class object (`board.set_outline`), and make "edit the points of this shape" discoverable.

## AXT-12 Fab files were made with `kicad-cli`, not Kelvin (S1)
j1 calls 93, 94: gerbers, drill, BOM and position files came from KiCad's CLI, and the final DRC and ERC too. The agent trusted the other tool for the hand-off. Part of the cause: `kelvin --help` prints `Usage: kicad-cli …` (call 3), so the agent did not know Kelvin's own CLI was a different program, and no `do` verb said "make the fab package". Fix: `kelvin.fab({house})` in the default surface, returning the file list and a preflight verdict; make the CLI name itself.

## AXT-13 Kelvin's checks said clean where KiCad's said 41 and 56 warnings (S2, to verify)
j2: Kelvin `drc()` → warnings 0; KiCad 10.0.7 on the same file → 41 `lib_footprint_issues`. j1: Kelvin ERC clean; KiCad → 56 `lib_symbol_issues` / `footprint_link_issues`. Either the agent session has no library tables loaded (then the checks should say "library checks skipped: no libraries"), or the checks are missing. Verify which; a silent skip is the fault either way.

## AXT-14 Reading a schematic still means reading the file (S2)
j3: 17 shell calls, most of them Python over `.kicad_sch`, `.kicad_sym` and `.kicad_pro` text: pin names of a symbol, the project's rule values, which sheet holds a part, text search for a note. Kelvin's `find` answered board questions well (nets, pads, tracks, widths) and the agent did not get the schematic's meaning from it. Fix: schematic queries on par with board queries (`find {kind:"pin", ref}`, sheet of a part, net of a pin, text and field search, the project's rule values as data).

## AXT-15 No measurement, no annotated picture (S2)
j3 calls 17, 21, 38 to 53: the agent wrote its own point-to-segment distance function to measure a 0.068 mm pair gap, sampled a grid of points to find a plane's coverage, then looked for PIL, ImageMagick, Swift, rsvg and Inkscape to draw callouts, and finally wrote a PNG encoder in Python. About 15 calls for three pictures. Fix: `kelvin.measure(a, b)` (clearance between two items, the narrowest gap of a pair, the neck of a net, coverage of a zone over a box), and `render {save: "file.png", marks: [{at, label} | {from, to, label} | {box, label}]}`.

## AXT-16 `render {violation: 1}` fails after any edit (S3)
j1 call 79: "no check ran on revision 101". Fix: run the check when the number is asked for, or keep violation ids stable across revisions when the item is unchanged.

## What worked and must be kept
- The four-tool surface with code mode: j2 did a whole board in 38 calls because one `do` could loop over connections and return a digest.
- Route failure messages that name the blocker and its coordinates.
- `open` returning a digest of the project (board size, layers, counts) in under 700 bytes for a small board.
- `verify` on save comparing DRC before and after.
- `render` with a box and annotations: the agent used it to look before each hand fix.

## What this says about the benchmark
None of the 16 items shows in `docs/ax/scoreboard.md`: the benchmark tasks start from an existing project, name the commands' domain, and stop before fab. These three jobs should become the regression suite (with j1's spec varied per run so it cannot be memorised), scored on: finished or not, KiCad-clean or not, tool calls, tokens, shell calls (each one is a hole in the surface), and tool errors.
