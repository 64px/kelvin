# 022-drc-formal

Brief: `~/kelvin-build/briefs/022-drc-formal.md`. Branch `022-drc-formal` from `022-incremental-drc` round-1 head e2d75859a. PC seat `seat-eng2`. Evidence: `~/kelvin-build/022/drc-formal/`. TLC: `~/kelvin-build/tools/tla2tools.jar` (v1.7.4, sha256 936a2620...; Java 17).

Method (orchestrator, 2026-12-21): `create-formal-verification-skill`, `statechart`, `maintain-formal-verification-skill`. Deliverables: the verify skill `.claude/skills/verify-incremental-drc/SKILL.md`, the app-protocol chart in the report, a maintain pass after round 2 lands, a red-team pass.

## State

- Started 2026-12-21 08:20.
- L1: `docs/formal/incremental-drc/IncrementalDrc.tla` (+ `.cfg`, `run.sh`): items, two zones with fill, net propagation, three provider classes, the update of incremental/{mod,diff,fills,merge}.rs, the check/edit state machine. TLC runs on the Mac (Java 17, tla2tools 1.7.4).
- L4: `crates/engine/src/pcb/drc/incremental_formal_tests.rs` (scenario tests) and `incremental_sweep_tests.rs` (every corpus board under 6 MB: single edits from one checked base, undo, and track probes placed at clearance+1, clearance, clearance-1 from an anchor track), run on the PC.

## Findings (locality bugs go to the orchestrator at once)

1. 2026-12-21 08:55, sent to the orchestrator: speed-plan section 3 rows 13 (library_parity), 15 (misc drawing sheet cache) and 27 (text_mirroring) say the input is "in Key/same_frame". It is not: `visible_layers` comes from the .kicad_prl on disk (drc/job.rs:126-133, written by app layers_panel/appearance.rs:223), the footprint libraries from the fp-lib-table on disk (job.rs:148), the drawing sheet from the .kicad_wks file (job.rs:344-363). `Key` is (path, project, rules text, rules file, wanted). Nothing is wrong on round-1 code (those providers run whole). Narrowing them needs a digest of the three inputs in Key, or leave them whole.
2. Not bugs on round-1 code (e2d75859a): a zone fill kept alive only by a pad 65 mm away through a track chain (delete the pad, delete a chain track), and two tracks of different nets on one 20 mm free pad (six edits, both file orders). Incremental equals full in content and order on both (PC run 2026-12-21, `incremental_formal_tests`).

3. 2026-12-21 09:35, plan risks for Opus (details and file:line in `docs/formal/incremental-drc/locality.md`): F2 connectivity radius `E` too small for `check_not_centered_on_via` with a large via (net 0 not covered by the net rule); F3 solder_mask findings depend on first-seen order state (`aperture_net_map`, `checked_pairs`, first colliding triangle), so a regional rerun must reproduce item and tree order or rerun the side whole; F4 silk carry misses a pair that had no hit when a net-conditioned rule starts to apply (needs `changed` to hold renetted items); F5 oblong NPTH pads are edges but `reaches_outline` ignores them (safe in round 1 only because `edge_clearance` rebuilds the tree whole); F6 courtyard dirty box must be the footprint box; F7 sliver components must keep each outline's vertex sequence. The orchestrator thread was waiting on a question at 09:35 and refused the message; resend when it reads.
4. Round 1 sweep (PC, seat-eng2): 4 boards (pic_programmer, multinetclasses_drc, notched_zones, zone_filler) 214 edits, 0 mismatches; 3 zone boards with the base rebased after a Run's fills merge into the board (`merged_edits`): 203 edits, 0 mismatches, merge gives the same findings on all three. Logs `sweep-4boards-setting0.log`, `sweep-merge-1.log`.
5. TLC: `AfterEdit.tla` (app protocol) 1250 distinct states at MaxVer=5, six rules hold; four breaks each violate their rule (label, drop, share, merge). `IncrementalDrc.tla` at MaxEdits=3: breaks nets, zones, order violate. Break `spread` survived with the lower-priority zone the only one that removes islands (259,430 distinct states, no error): vacuous, because the fill of the higher-priority zone is local; the constant `AlwaysTwo` lets that zone remove islands too, and then `spread` is caught within a minute.

## Decisions

