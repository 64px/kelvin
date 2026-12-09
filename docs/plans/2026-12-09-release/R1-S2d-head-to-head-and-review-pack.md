# R1-S2d Head to head with Freerouting, and a blind pack for a human to judge

| | |
| --- | --- |
| Track | Autorouter, the new core. Stage A (correct, fast, measured); the stage B and later sign-offs use it |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group R-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it runs an external program on the same inputs and must keep the comparison fair. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group R-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: Neon (is the comparison fair; the review protocol), then the orchestrator |
| Size | M, about 900 changed lines (xtask 650, tests 120, protocol text 130) |
| Depends on | R1-S2a, R1-S2b |
| Blocks | R1-gate (release gate rows), the stage B sign-off |
| Owns | new `xtask/src/router_vs_freerouting.rs`, new `xtask/src/router_review_pack.rs`, `docs/progress/router-review-protocol.md` (new) |
| Shares | `xtask/src/main.rs` (two match arms) |

## Outcome

- `cargo xtask router-vs-freerouting` runs Freerouting 2.6.0 and Kelvin on the same stripped boards and prints, per axis, who wins. It is a nightly and release check, not a merge gate (spec section 9, question 3). It needs a Java runtime and a jar outside the repository.
- `cargo xtask router-review-pack` writes, for the boards of the chosen stage (`--stage B`: two counted boards and two shown; `--stage C`: the eight of spec 10.1), a folder of blind images (designer, Kelvin, Freerouting, same crop and scale, labels shuffled with a key kept apart) and a scoring sheet. A human fills the sheet. This is the gate that the proxies of R1-S2b cannot replace.
- Closes: the proof half of R14 (keepability) and the win condition of spec section 3.3 (head to head).
- Rows that turn green: none until a router stage lands; the pack and the runner exist and run on today's router (they must show today's router losing, which is the check that they are fair).
- Risk experiment: none.

## Findings covered

None (measurement packages). The challenge that this package answers is the orchestrator's first: keepability measured only by proxies.

## How the code works today

`xtask/src/specctra.rs` already uses `kelvin_engine::specctra::export::export_board_to_specctra_file` and `kelvin_engine::specctra::import::import_specctra_session` against an oracle folder, so Kelvin writes a DSN and reads a SES in-process; no `kicad-cli` step is needed for either. Rendering a board to PNG headless is `cargo xtask board-plot` / `--snap` (`xtask/src/board_plot.rs`, fixtures in `xtask/fixtures/board-plot`); the render rules and the "design in the real app" preference apply to anything the owner is shown. `kicad-cli` is reached only through `crate::kicad_cli::command()`. Java is at `/usr/bin/java` on this Mac (check `java -version`; macOS ships a stub that prompts for an install: the runner must detect that and say so). The jar is not in the repository and is not downloaded by the runner.

## Work, in order

1. **Runner inputs.** The jar path from the env var `KELVIN_FREEROUTING_JAR` (default `~/kelvin-build/freerouting/freerouting-2.6.0.jar`); missing jar or Java is an error with the instruction "ask the owner to put the jar there; the runner never downloads it". Rows: the whole-board rows of T1 to T4 of the suite (R1-S2a), stripped as in S2a.

2. **Freerouting pipeline, per board** (spec section 3.3):
   a. Export the DSN with Kelvin's exporter; time `t_export`.
   b. `java -Xmx8g -jar <jar> -de board.dsn -do board.ses -mt 1 --gui.enabled=false`, timeout 300 s; also one run at the default thread count to expose the `-mt` artefacts; time `t_route`. Capture exit code and stderr tail. Use the flags of the 2.6.0 release as documented in its `docs/command_line_arguments.md`; if a flag is rejected, record the message and use the nearest documented flag, and say so in the table.
   c. Import the SES with `import_specctra_session`, refill all zones, time `t_import`.
   d. Score the result with the same scorer as Kelvin's (`router_bench::score`, R1-S2b) and the same independent completion and DRC measurement (R1-S2a step 4).
   Decision: both routers get the same stripped board, the same zones, the same rules, and the same wall-clock limit (the larger of the row timeout and 300 s). Reason: the win condition says "identical inputs, no cherry picking". Fairness traps to avoid: do not give Freerouting a board with the pours removed (users do, but the comparison is about a user who keeps them: record both variants and print both); do not count Freerouting's time without `t_export` and `t_import` (the end-to-end figure is the user's cost).

3. **The Kelvin side** runs through `router-bench --row` (S2a) so that the numbers are the same code path as the ledger.

4. **The table.** For each board, per axis: completion, KiCad DRC new, vias vs designer, length vs designer, `hv_share`, acute junctions, DFM margin median, pair skew and coupled share, plane gap crossings, wall time end to end, determinism (two runs equal). Spec section 3.3 step 4: the win condition for v1 is that Kelvin beats Freerouting on every axis averaged across T1 to T4 and never loses on DRC errors after refill, pair skew, total wall time, `hv_share` and DFM margin, and determinism. Print `win`, `loss`, `tie` per axis per board and the average. Exit status 0 always: this is a report, not a gate (the nightly job reads the table).

5. **The review pack.** `router-review-pack --stage B|C --out DIR` (`--boards` overrides the list; stage B default `sonde,pic_programmer` counted plus `stickhub,onair` shown):
   - For each board: the designer's board, Kelvin's result (the run of the current tree), Freerouting's result, each rendered headless to PNG at the same 1600 x 1000 size on the same crop (the board's bounding box plus 2 mm), same layers on (copper, pads, silkscreen off, zones on at 40 % opacity), through `board-plot` code, no window. Light theme (the app's default).
   - Names: `<board>/A.png`, `B.png`, `C.png` assigned by a seeded shuffle (seed written to `key.json`, which is not shown to the reviewer). `sheet.tsv` has one row per board and image with empty columns for the answers below.
   - Questions per image (the whole protocol is in `docs/progress/router-review-protocol.md`, step 6): (1) "Would you keep this board as routed and finish by hand?" yes / no / only with edits; (2) "List up to five things you would change first" (free text, counted); (3) "Which of the three would you start from?" once per board; (4) "Which looks hand-routed?" once per board.
   - Reviewer: the owner, and if possible two engineers who have not seen the labels. The stage B pack takes about 20 minutes per judge (12 packets); the stage C pack about 45 minutes (24 packets, spec 10.1).
   - **Protocol of spec 10.1 (Neon, review round 1), which replaces my four questions where they differ.** Each packet gets one verdict `Keep` (fab as is, or 5 minutes of polish), `Fix` (10 to 30 minutes) or `Redo`; every `Fix` and `Redo` carries at least one tag from the fixed list `diagonal_slashes`, `swiss_cheese_vias`, `split_return_plane`, `thin_power_or_decap`, `bad_diff_pair_or_skew`, `acid_trap_or_pad_entry`, `tight_dfm_hugging`, `bga_choke`, `crosstalk_or_analog`, `weird_detour`, `other` and one sentence. Blinding: the same renderer, 300 dpi, theme, crop and layer pack for all three variants (all-copper plus `Edge.Cuts`; `F.Cu`; `B.Cu`; each inner layer; two 4x zooms on the densest area); silkscreen text, title block, timestamps and DRC markers hidden; zones refilled by the same filler; teardrops hidden in the blind render and audited in DRC; one identical electrical header line per packet (`Unconnected: N | KiCad DRC errors: E | Vias: V | Length: L mm | Max pair skew: S mm`). Calibration: a judge who marks more than 40 % of the human originals `Redo` is investigated before the votes are counted.
   - **Two sizes of the pass, because the release is stages A and B.** Stage B sign-off (this release): the two T1 boards that stage B promises (`sonde xilinx`, `pic_programmer`), three variants each, at least three judges (the owner and two engineers), 6 packets per judge. Pass: Kelvin `Keep + Fix` on every one of the 6 ratings of the 2 boards by a majority of the judges, `Keep` on at least one of the two boards by a majority, no `Redo` by a majority, and Kelvin at least equal to Freerouting's median verdict on both boards. The pack also carries `StickHub` and `One-Air-Max` as partial or failed results, shown but not counted, so that the judges see what stage B does not claim. Stage C sign-off (later version): all eight boards of 10.1 (`sonde xilinx`, `pic_programmer`, `StickHub`, `multichannel_mixer`, `One-Air-Max`, `CM5_MINIMA_3`, `RoyalBlue54L-Feather`, `vme-wren` DDR4 Byte0+1 crop), 5 judges (3 with shipped 4-layer boards), 24 packets each, pass bar of 10.1 (`Keep + Fix >= 80 %`, `Keep >= 50 %`, `Redo <= 15 %`, no board with a majority `Redo`, higher median than Freerouting on 7 of 8). The tool writes both packs from one command (`--stage B|C`). **Open for the owner**: the reduced stage B pack is my proposal; Neon's text defines only the stage C gate.
   - Feedback loop (10.1): a tag that two judges cite on two boards, or that is attached to a `Redo`, becomes a computed metric in R1-S2b and a ledger row before the next milestone. Protocol file lists the mapping (`diagonal_slashes` to `courtyard_diagonal_crossing_mm`, `swiss_cheese_vias` to `via_density_peak_per_cm2`, `weird_detour` to `open_space_detour_ratio`, `bad_diff_pair_or_skew` to `breakout_asymmetry_mm`); the three metrics not yet in S2b are added only when a tag asks for them.
   - The pack is regenerated from the current tree on every stage sign-off, not per merge.

6. **Write the protocol file** `docs/progress/router-review-protocol.md`: what is shown, how labels are hidden, the four questions, the pass rule, where the sheets are stored (`docs/progress/router-review/<date>/`), and that a reviewer's name is stored as a letter, not a name. Plain prose, no filler.

7. **Run both on today's tree** (after R1-S2a and R1-S2b) with the jar: the table must show Freerouting ahead on completion on the dense boards and Kelvin ahead on nothing it cannot be ahead on; that is the sanity check that the comparison is fair. If Kelvin wins everywhere on today's tree, the comparison is wrong: stop and find out why.

## Proof

- **Fair inputs**, kind "guards a contract" (the comparison must not feed the two routers different boards): `both_routers_get_the_same_stripped_board`: unit test of the function that prepares the pair of inputs: the two copies have equal copper hash (empty), equal zone count, equal rule text. Mutation: let the Freerouting copy keep one track; fails.
- **Blind**, kind "guards a contract": `the_pack_hides_which_image_is_whose_and_the_key_reproduces_it`: with a fixed seed the shuffle is the same on two runs; the three PNG names of a board are a permutation of `A B C`; `key.json` maps each to the source. Mutation: write the source into a file name; the test greps the pack folder for `kelvin`, `freerouting`, `designer` in names and fails.
- **Gate**: the run of step 7, the table pasted into the progress file, and the pack folder path. The pack must open and be legible: look at the six images of two boards yourself and say what you saw (AGENTS.md: UI and render output is judged by eye).
- No network access in tests (`KELVIN_OFFLINE=1`): the runner is not a test; the unit tests above do not start Java.

Neon reviews: the flags and the single-thread/default-thread pair; whether removing pours for a second variant is fair; the pass rule.

## Out of scope

- Any change to the router.
- Hosting a nightly job: R1-gate says who runs it.
- Bundling or downloading Freerouting (disputed copyright history, router-user-feedback 10): never.

## Owner decisions

1. **The jar and the Java runtime.** The head to head needs `freerouting-2.6.0.jar` and a real Java runtime on the machine that runs it. Recommendation: the owner downloads the jar once from the project's release page into `~/kelvin-build/freerouting/`, outside the repository, and the nightly job runs on the Mac only. Default if no answer: the runner and the pack are built and tested, the table rows `vs_freerouting.*` stay `n/a` in the ledger, and the stage sign-off lists the head to head as not run.
2. **Who reviews the pack.** Recommendation: the owner plus two outside engineers, blind. Default if no answer: the owner alone; the sign-off says "one reviewer".

## Dropped

None.
