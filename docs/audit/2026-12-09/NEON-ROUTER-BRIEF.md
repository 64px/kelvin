# Brief: the Kelvin autorouter, from "a joke" to competent

You are the algorithm lead for Kelvin's autorouter. Kelvin is a PCB design tool in Rust (a port of KiCad 10 with a new command core). You investigate and design; you do not implement. Your output is one specification that a cheaper model (Claude Sonnet 5.5) builds from step by step, without you, and that the owner reads to decide scope.

## The owner's vision, in their words

"Most of the hardware guys all think the autorouter in KiCad is a joke. It takes sometimes an hour. And it's mostly for simple stupid jobs, not a proper thing that people would actually use. I want the Kelvin autorouter to be actually competent. I want it to be usable in anything really, fixing all the problems that people complain about KiCad's autorouter."

KiCad itself has no autorouter: users export Specctra DSN to Freerouting (Java) and import the session back. So the bar is: beat Freerouting and the Freerouting workflow on every axis a board designer cares about, and reach results a professional would keep, not redo. The owner's standing rule for this product: better than KiCad on everything, and correctness is never traded away. Be ambitious. If something truly cannot be done, say so with the proof; that statement is then treated as the floor.

## What exists (read all of it before designing)

Frozen code: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (commit `98a8c364c`). Read only there.

- The autorouter: `crates/engine/src/core/pcb_route_auto.rs`, `pcb_route_auto_job.rs`, `pcb_autoroute.rs`, `pcb_route.rs`, `pcb_route_connect.rs`, `pcb_route_field.rs` and `pcb_route_field/`, `pcb_route_couple.rs`, `pcb_route_pair.rs`, `pcb_route_pairs.rs`, `pcb_route_spec.rs` and `pcb_route_spec/`, `pcb_route_tune.rs` and `pcb_route_tune/`, `pcb_route_close.rs`, `pcb_route_limits.rs`, `pcb_route_verify.rs`, `pcb_route_explain.rs`, `pcb_route_why.rs`, `pcb_unroute.rs`, `pcb_repair.rs`, `route_loans.rs`, `route_steps.rs`, and their `route_*_tests.rs`.
- The ported KiCad interactive router (push and shove, walkaround, optimizer, diff pair placer, meander placers): `crates/engine/src/router/`.
- The benchmark: `xtask/src/route_bench.rs`, `xtask/src/router.rs`.
- The app side: `crates/app/src/shell/tools/route/autoroute.rs`, `autoroute_card.rs`, `route/loan.rs`.
- The agent side: `board.autoroute` in `crates/engine/src/ax/` and `crates/ax/src/do_tool.rs`.
- History and measurements: `docs/release/0.2.0-router.md` (what was promised to users), `docs/progress/perf-pf-router.md`, `perf-pf-route2.md`, `perf-pf-route3.md`, `perf-pf-router-pairs-design.md`, `docs/progress/v02-ax-eff.md` (task 6), critic reports `~/kelvin-build/critic/pf-router*.md`, `~/kelvin-build/critic/c-tune.md`, the earlier plan `~/kelvin-build/tmp-ar/plan.md` and `plan2.md` with `tail-a.md`, `tail-a2.md`, `tail-b.md`, and an earlier Neon run's probes in `~/kelvin-build/tmp-neon-ar/*.py`.
- KiCad 10 source: `~/kelvin-ref/kicad` (router in `pcbnew/router`, Specctra in `pcbnew/specctra_import_export`). Corpus boards: `~/kelvin-ref/kicad/demos`, `~/kelvin-ref/kicad/qa/data`, and `~/kelvin-build/designs`.

Published numbers today: CM5 Minima 25 of 25 connections in 3.5 s (12 nets only); Jetson AGX Thor baseboard 6 of 8 connections in 209 s; Open Air Max 131 of 169 connections for 60 nets. No whole-board run from an unrouted state is published. Not covered: skew matching, sizes by rule area, a net crossing itself.

## Limits

- Read-only on every repository and worktree. Write only under `~/kelvin-build/audit/` (your files) and `~/kelvin-build/tmp-audit/neon/` (scratch).
- A release `kelvin` binary of this commit appears at `~/kelvin-build/target-install/release/kelvin` when `~/kelvin-build/audit/build.log` ends with `exit 0`. You may run it (the command line program only; never `kelvin-app`, which opens a window on the owner's screen) on copies of boards in your scratch folder: one process at a time, at most 10 minutes each, because this is the owner's working laptop. No `cargo`, no build.
- The web is allowed and expected for research.
- Start no sub-agents. Ask the user nothing.
- Never end your turn while work remains. Write the output file early and extend it.

## What to find out

1. **The real state.** What algorithm is built, stage by stage; what each stage can and cannot do; where time goes; why connections fail (anatomy of the failures on Jetson, Open Air Max, StickHub, the USB pair of bench task 6). Where the code is unsound or sloppy, name it (file, function, the defect). Run the binary on fully unrouted copies of corpus boards (strip tracks and vias, keep zones and footprints; small 2-layer, medium 4-layer, dense 6+ layer with BGA) to get honest whole-board numbers: completion, time, vias, length against the designer's own routing, DRC result.
2. **What people hate.** Collect the concrete complaints about Freerouting with KiCad and about autorouters in general (KiCad forum, Reddit r/PrintedCircuitBoard and r/KiCad, EEVblog, Hacker News, Freerouting's issue tracker), with links: hours of run time, ugly meandering routes, too many vias, ignored net classes and custom rules, no differential pairs, no length matching, no BGA fanout, power nets routed thin, planes ignored, no partial routing or protection of existing work, non-deterministic results, DRC errors after import, no explanation of failures, no control. Turn each into a requirement.
3. **The state of the art.** What makes a router good and fast: Freerouting's room-based gridless expansion with rip-up and its optimizer passes; Specctra and Allegro PCB Router; TopoR and topological (rubber-band) routing; negotiated congestion (PathFinder) and its PCB variants; global routing then detailed routing; layer assignment; Steiner topology (FLUTE) and net ordering; escape routing and BGA fanout (ordered escape, network flow); bus and differential pair routing; length matching; via minimisation; any-angle and 45 degree styles; parallel routing; learning-based products (Quilter, DeepPCB) and what they actually deliver; recent open-source work. Cite papers and sources. Say what transfers to Kelvin and what does not.

## What to deliver: `~/kelvin-build/audit/router-spec.md`

One self-contained document. A Sonnet-class builder must be able to implement from it without asking a question.

1. **Verdict on today's router**: one page, blunt, with the measured numbers and the structural reasons.
2. **Requirements**: the complaint catalogue mapped to requirements, each with a measurable acceptance test.
3. **The bar**: a benchmark suite of named corpus boards routed from zero and in partial mode, the metrics (completion, wall time, vias, total length and worst detour against the designer's routing, DRC-clean by KiCad 10's DRC, determinism, existing copper unchanged), and target numbers for the first release and for the release after. Include a head-to-head protocol against Freerouting on the same boards.
4. **Architecture**: the pipeline you recommend and why this one and not the alternatives you rejected. Cover: constraint and rule extraction (net classes, custom rules, rule areas, pair and length and skew rules); topology per net; power and plane-aware handling (zones, via to plane, wide tracks, neck-down); fanout and escape for BGA, QFN and fine pitch; global routing and layer assignment; detailed routing; conflict resolution (negotiation, rip-up and reroute, shove); differential pairs as first-class objects including via pairs; buses; length and skew closure; post-route optimisation (mitering, via removal, straightening, teardrops left alone); verification (what is checked exactly, when); partial and incremental modes (selection, net, class, area, keep or allow moving existing copper); determinism, cancel, progress, time budget with anytime result; parallelism; memory.
5. **Data structures and algorithms**: exact definitions, pseudo-code for each non-trivial algorithm, cost functions with their constants and how to tune them, complexity, and the invariants. Where the ported KiCad router is reused (as legaliser, shove engine, optimizer, pair placer, meander placer), say exactly through which entry points and what its limits force.
6. **What happens to today's code**: per file, keep, change or delete, with the reason.
7. **The user-facing contract**: what the app and the agent tool show before, during and after a run (what the router understood, the preview, per-connection failure reasons that name the blocker and the fix, what to tick), and how the user steers it (guides, keep-outs, layer bias, protect, reroute this).
8. **Build plan**: ordered steps, each one or a few commits: files to touch, the algorithm section it implements, the test that proves it (the failure it must show first), the benchmark number it must reach, what must not regress, and the size (S, M, L). Mark the cut line for the first release and say what a user gets at that line. Name the three biggest risks and the experiment that retires each.
9. **Open questions for the owner**: only decisions that are truly the owner's, each with your recommendation.

Keep a second file `~/kelvin-build/audit/router-evidence.md` with the raw measurements, commands and source links behind the spec.

Final message: the two paths, the verdict in three lines, the cut line of the first release in three lines.
