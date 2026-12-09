# A1a Generated jobs, change and review jobs, an all-families grader
Lane: [A-1 lead](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ac6066488-9a96-44de-a2cb-f189dd3b3a2b)   Model: Sonnet 5.5   Branch: int/A-1   Commits: 6e85c44c7..978ab8794
Files changed: 35; grade.rs 439, design.rs 341, review.rs 338, bench_ax/tasks.rs +207, spec.rs 204
Steps done: every part of the Outcome (generator, sealed pool, four families, grader, grading env, report, neutral examples, held-out retired)   Steps not done: no live run (EXECUTION.md 5)
Anchors that had moved or were gone: ~/kelvin-build/audit/ax-runs and bench-runs gone; j1/j2/j3 prompts recovered verbatim from the audit transcript into bench_agent/frozen/
Ran (seat-mac, merged with v02 0cb1a2c91; kicad-cli 10.0.7):
- test -p xtask --bin xtask -- bench_agent bench_ax: "ok. 15 passed; 0 failed; 1 ignored"
- xtask bench_agent::grade --ignored (real kicad-cli): "ok. 1 passed"
- test -p kelvin-cli --bin kelvin: "ok. 43 passed; 0 failed; 6 ignored"; test -p kelvin-ax --lib the_instructions_fit: "ok. 1 passed"
- gates: comments, dead-pub, dup-fn, swallow, kicad-cli-check pass; file-size and test-bar fail on v02's own files (below)
- by hand: route seeds 1-12 and review seeds 1,2,5,6,7,8 with unsolved and reference answers; --dry for design and change; no agent started
Tests added: seed gives same/different job; every generated design job names stock parts; grader fails one unrouted net, passes the original; defect matching by ref or place; strip removes tracks on numbered and named nets. All seen failing: yes
Scenes rendered and judged: none (no screens)
Deviations from the package: sealed pool is JSON, not TOML (no new dependency); part rules are globs, not regexes; netlist read as kicadsexpr; positions from bench_ax parse_pcb, size and holes from `pcb export stats`, no gerber parse; seeding is data, not closures; review defects are text edits, natural ones computed from the corpus original (no known.json); route pool has 8 boards (multichannel_mixer's reference answer fails clearance); route/change DRC counts new errors against the seeded board; arg help in engine pcb_route, pcb_create, pcb_place_near also neutralised (outside Owns, needed for the Outcome); KiCad arm told the stock folder that exists; oracle::Run gained `config`
For A1b: arms live in bench_ax::agent::command(arm, run_dir, kelvin); bench_agent/run.rs calls it.  For A9d: family code is in xtask/src/bench_agent/, not bench_ax/families
Unsure about: the design grader is proven on a fixture, not on an agent-made design; not every planted review defect is DRC-visible (low minimum widths); cost figures in docs/ax/bench-agent.md are estimates; 0.42 claims left unchanged for the owner: site/src/content/every.json:52, docs/ax/scoreboard.md:65,87
Lead's verdict: accepted in batch 1 (built by the lead; no second reader)
