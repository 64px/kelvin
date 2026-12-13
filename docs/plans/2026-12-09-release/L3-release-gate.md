# L3 The release gate, and the limits the notes must state

| | |
| --- | --- |
| Track | Launch ledger |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group O-L (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it builds three new checks (one touches the app's command line) and decides, row by row, what the notes must say. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group O-L (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | L, about 1,300 changed lines (xtask 700, app flag 150, scripts 200, notes and docs 250) |
| Depends on | L1 (README and notes numbers), O2b (the demos and the first-run notes), the first-run scenes of O2a |
| Blocks | the release |
| Owns | `xtask/src/scene_honesty.rs` (new), `xtask/src/readme_claims.rs` (new), `xtask/src/main.rs` (three match arms), `xtask/checks/scene-twins.txt` (new), `xtask/ax-jobs/` (new), `xtask/release-smoke/` (new scripts), the `--list-scenes` and `--smoke` flags in `crates/app/src/main.rs`, `docs/release/0.2.0-notes.md` (the "Known limits" section), `docs/progress/release-checks.md` (the gate's own result lines) |
| Shares | `xtask/src/main.rs` and `crates/app/src/main.rs`: append arms and flags only. `docs/release/0.2.0-notes.md`: O2b edits the first-run paragraph, L1 edits the numbers; this package adds a section. `xtask/src/package.rs`: the release packaging package of another writer; this package adds assertions to `check` only. |

## Outcome

- One document, below, lists the checks that must be green before the first public release, in the order to run them, with the command of each. A person or a script can walk it top to bottom.
- Four checks that this audit shows are missing exist: a scene-honesty check that fails when two scenes that should differ render the same picture, a real-window smoke run for each platform, the three real agent jobs as a regression suite, and a check that the README's numbers equal the scoreboard they cite.
- Every ledger row that is not a fix (L1) and not a person's job (L2) has a decision: state it in the notes, cover it by a gate, leave it as internal, or fix it before release.

## Findings covered

The rows of `docs/audit/2026-12-09/known-open.md` not held by L1, L2, O1, O2a or O3b are in the second table (section "The limits table"). The first table is what the gate itself closes.

| id | severity | one line | current anchor |
| --- | --- | --- | --- |
| UI-b3-29, UI-b3-35 and the "staged states that do not show their state" theme (`docs/audit/2026-12-09/ui-findings/b3.md` line 730; UI-b6-54 for the panic case) | S2 | Byte-identical scene pairs prove a staged state never reached the screen; a scene can fail to render and be dropped | `crates/app/src/shell/scene_table.rs` (the scene list); `crates/app/src/main.rs:129-132` (`--scene`, `--snap`); commit `7f5053eaa` made scene staging errors panic. The check of step 1 closes the class. |
| KNOWN-36 | S2 | Heavy-board 5-seed gates for the region DRC never ran | `docs/progress/v02-orchestrator.md` (ax final head `72de810f8`); G4 below. |
| KNOWN-100 (gate half) | S2 | README's "7x faster, 138 of 138" rests on an older, loaded scoreboard | `README.md:10,15,31,51,60`; `docs/speed/scoreboard.json`. Step 4. The machine run is L2 row 23. |
| research P1, P8 | S2 | No automated proof that a fresh first run reaches a board | step 2 (`--smoke-first-run`). |

## How the code works today

**Scenes.** `crates/app/src/shell/scene_table.rs` is a table of `(name, fn(&mut State))` entries (about 1,200 screens). `kelvin-app --scene <name> --size WxH --scale N --at T --theme <t> --snap out.png [project]` renders one headless (`crates/app/src/main.rs:129`). The audit's wrapper `~/kelvin-build/audit/ui/snap-scene.sh` passes `pic_programmer.kicad_pro` by default; many scenes therefore render with a project open behind them. A scene must not depend on that argument.

**Gates.** The project's own checks are in `AGENTS.md` "Verification" (`cargo xtask roundtrip`, `cargo xtask oracle <kind>`, the fab second comparison, the snapshot judgement) and `docs/briefs/lanes.md` rules 6, 21, 29, 30, 38, 42. `cargo xtask <name>` arms are in `xtask/src/main.rs:178-270`. Allow lists live in `xtask/checks/` and may only shrink (rule 38).

**Packages.** `cargo xtask package <folder> [--stock-from ...]` and `cargo xtask package-check <folder>` (`xtask/src/package.rs:267`).

**The real agent jobs.** `~/kelvin-build/audit/ax-runs/` holds `run.sh`, `analyze.py` and, for each of `j1` (design a sensor node from a text spec), `j2` (route `pic_programmer` with all 376 tracks and vias stripped) and `j3` (review `cm5_minima` for fab readiness), a `prompt.txt` and the transcript of the audited run. The orchestrator's reading is `docs/audit/2026-12-09/ax-transcripts.md`: j1 598 s, $1.88, 97 tool calls (77 Kelvin, 20 shell), 8 tool errors; j2 176 s, $0.53, 38 calls, 0 shell, 1 error; j3 649 s, $2.04, 58 calls (17 shell), 1 error. Each job finished.

## Work, in order

1. **Scene honesty.**
   - Add `--list-scenes` to `crates/app/src/main.rs` (print the names of `scene_table`, one per line, exit 0).
   - New `cargo xtask scene-honesty [--size WxH] [filter]` in `xtask/src/scene_honesty.rs`: for each name, run `kelvin-app --scene <name> --size 1440x900 --snap <scratch>/<name>.png` **with no project argument**, one process at a time (rule 6: memory), hash the PNG pixels with the standard library's hasher over the decoded RGBA (no new dependency: use the `png` crate the app already uses; confirm in `crates/app/Cargo.toml`). Also render the baseline once: `kelvin-app --snap <scratch>/_base.png` (the default window with no scene). Rules: (R1) two scenes with the same hash fail unless the pair is listed in `xtask/checks/scene-twins.txt`; (R2) a scene whose picture equals `_base` fails (its staging was dropped) unless listed; (R3) a scene whose stderr holds `panic` fails; (R4) a scene that exits non-zero fails; (R5) a scene listed in `scene-twins.txt` that now differs fails ("the list may only shrink", rule 38: the check prints the stale line). Generate the first `scene-twins.txt` from the current tree, one line per pair or scene with the audit finding id beside it (`UI-b3-28`, `UI-b3-29`, `UI-b3-35`, `UI-b3-43` are known; the rest get `unfiled`), and commit it. Time: about 1,200 scenes; budget 25 minutes; run it in the lane's slot, not beside a build.
   - Test (kind: logic no gate reaches): `scene_honesty::two_equal_pictures_fail_and_a_stale_twin_line_fails` with in-memory hashes; break: swap `==` for `!=`.
   - What it must catch today (the proof): the audit found `welcome.png` equal to `welcome-first-run.png` (UI-b3-43) and byte-identical pairs among `inspect-dimension*`, `manager-tree-*`, `pad-backdrill`. Before O2b the check fails on the welcome pair; after, it does not.
2. **Real-window smoke, per platform.** In `crates/app/src/main.rs` add `--smoke <project> [--smoke-first-run] --smoke-out <file.json>`: opens the real window (not headless), loads the project, waits for the first full frame (`State.first_frame`, `shell/mod.rs`, near line 2840), draws 60 more frames, reads back the canvas region, writes `{ adapter, backend, driver, os, window_size, first_frame_ms, board_footprints, distinct_colors_in_canvas, errors }` and exits 0 only when: the adapter name is non-empty; `first_frame_ms < 10000`; `board_footprints` equals the project's count; `distinct_colors_in_canvas >= 8` (a blank or black window fails); no error was logged to stderr by the engine or the renderer. With `--smoke-first-run` start with an empty settings folder (`KICAD_CONFIG_HOME` pointed at an empty temp folder), assert the first-run screen's root key (`first-run`, O2a) is in the UI tree (`--tree` already dumps it) and that the screen's primary button is present, then press Esc through the app's own key handler and assert the welcome screen follows. Scripts in `xtask/release-smoke/`: `mac.sh` (runs the packaged `Kelvin.app` through `launchctl asuser "$(id -u)"` so it has the desktop session), `windows.cmd` (from the desktop session, as `run-interactive-tests.cmd` does: rule 31 forbids reaching another session), `linux.sh` (`xvfb-run -a` with Mesa's software Vulkan `lavapipe`, `VK_ICD_FILENAMES` set; this one needs no human and can run on the PC under WSL or any Linux box). Each script runs `pic_programmer` and `--smoke-first-run`, copies `smoke.json` next to the package, and prints one pass or fail line. Rule 31 applies: an agent never opens a window on the owner's desktop; the Mac and Windows scripts are for the owner or a runner with its own session. Test (kind: guards a contract: a blank window must fail): `smoke::a_frame_of_one_color_fails_the_color_count` on the pure function that counts distinct colours. Break: lower the threshold to 0.
3. **The three agent jobs as a regression suite.** Copy `run.sh`, `analyze.py` and the three `prompt.txt` files from `~/kelvin-build/audit/ax-runs/` to `xtask/ax-jobs/` (not the transcripts). Add `xtask/ax-jobs/README.md` with the command, the setup (`kelvin ax setup --install claude-code`, headless `claude -p` with the four-tool Kelvin surface plus Bash, Read, Write, Edit, the model named in the README of the folder) and the scoring table. For j1 give the spec as a template with three variants (change the MCU, the sensor and the connector) chosen by a seed so that a run cannot be memorised. Scoring per job, written by `analyze.py` as one JSON line: `finished` (the agent's final message and the files exist), `kicad_clean` (DRC 0 errors and 0 unconnected on the result through the private wrapper `C:/kelvin-build/kcli` on the PC; `kcli` is the only allowed path, rule 29), `tool_calls`, `kelvin_calls`, `shell_calls`, `tool_errors`, `seconds`, `cost`. Pass: all three finished and KiCad-clean, `shell_calls` and `tool_errors` each at most the audited baseline plus 25 % until the AXT fixes land, then the baseline of the first release run. The run costs about $4.50 and needs an agent login: the owner supplies it (`envsync`), never CI.
4. **README claims equal the scoreboard.** New `cargo xtask readme-claims`: read `README.md`, `docs/release/0.2.0-notes.md` and `docs/speed/scoreboard.json`; extract by regex the figures of the README's speed section (the multiple, "138 of 138", "0.135", "0.22", "1.8 s", "48.8 s", "0.38 s", "7.14 s", "1.83 s") and the tool count and package sizes; compare each with the scoreboard's computed value (median, count, the six Jetson jobs) and with `kelvin mcp` (`tools/list` length in default and `--full-tools`) and the sizes in `docs/release/0.2.0.md`. Fail on any figure the README states that the data does not support (not "a rounding": print the data value). Allow a README figure to be marked `<!-- claim: unmeasured -->` only with a line in the notes' limits. Test (kind: logic no gate reaches): `readme_claims::a_figure_the_scoreboard_does_not_hold_fails`. The scoreboard itself must be rerun on a clean machine (L2 row 23); until then the check runs on the old scoreboard and the gate records "claims equal the old scoreboard, not rerun".
5. **The limits table and the notes.** Add a section "Known limits" to `docs/release/0.2.0-notes.md` that holds every row marked **N** in the table below, one line each, in the notes' plain voice (what a user sees, what to do). Do not add rows marked X or G.

### The gate, in the order to run it

Each line: what must be true, and the command. Run on the PC (Windows) unless it says Mac. Record each result in `docs/progress/release-checks.md` with date and build hash.

| # | Gate | Command or check |
| --- | --- | --- |
| G0 | Clean tree, version set, results file exists | `git status` is clean on the release head; `kelvin --version` shows the release; `docs/progress/release-checks.md` exists |
| G1 | The workspace checks are at zero (rule 42, 29, 30) | `cargo xtask comments`, `cargo xtask kicad-cli-check`, `cargo xtask test-bar`, `cargo xtask dead-pub`, `cargo xtask file-size`, `cargo xtask dup-fn`, `cargo xtask swallow`, `cargo xtask theme-check`, `cargo xtask font-oracle` |
| G2 | Tests pass and the ignored count did not grow | Run `cargo te`, `cargo ti`, `cargo to` and `cargo xtask release-tests`. Record the totals and reconcile ignored tests below. |
| G3 | No scene or test reached the network | `cargo xtask network-check` (after G2) |
| G4 | KiCad's files round-trip and the oracles agree (AGENTS.md Verification 1 to 3) | `cargo xtask roundtrip`, `cargo xtask pcb-roundtrip`, `cargo xtask sch-roundtrip`, `cargo xtask project-roundtrip`, `cargo xtask oracle drc`, `cargo xtask oracle erc`, `cargo xtask drc-compare`, `cargo xtask erc-compare`, the fab second comparison `cargo xtask fab-export-compare` and `cargo xtask fab-export-oracle`, `cargo xtask plot-compare`, `cargo xtask weird` (against its allow list). The region-DRC 5-seed runs of KNOWN-36 on the two heavy boards: record the command in the results file when run, or list KNOWN-36 as a limit |
| G5 | The parity ledger has no stale row and only accepted `unverified:` rows | `grep -rn "unverified:" docs/parity` lists only the hardware rows accepted in L2 row 27; `cargo xtask parity-without-oracle` is green |
| G6 | The packages build and pass their own check | `cargo xtask package <folder> --stock-from <share/kicad>` for each OS, then `cargo xtask package-check <folder>`; add to `check`: `share/kicad/demos/pic_programmer` present, `intro/kelvin-intro.mp4` present, the three SHA-256 values in the notes equal the files |
| G7 | Scenes are honest | `cargo xtask scene-honesty` (step 1) exits 0 with `scene-twins.txt` no longer than at the last release |
| G8 | Every first-run scene was judged | a person opens each `first-run-*`, `welcome*`, `open-*`, `preferences-agents`, `preferences-first-run` and `agent-bar-*` picture of the O packages and the `design-slop` audit list is in the PR; the keyboard-only pass of `docs/design-bar.md` section 5 is done on the first screen |
| G9 | A window really opens on each platform | `xtask/release-smoke/mac.sh`, `windows.cmd`, `linux.sh` (step 2) each print pass on the release package; L2 rows 1, 16 and 21 are pass |
| G10 | A real agent does the three jobs | Include j1, j2 and j3 in the single campaign under EXECUTION §5, after the owner approves its usage. Use the resulting transcripts for step 3. All three must finish KiCad-clean with shell calls and errors within baseline. |
| G11 | The human checks are in | `docs/progress/release-checks.md`: L2 rows 1 to 14 and 16 to 21 are pass, or fail with a filed finding and a line in the notes; row 22 (the first-run study) is pass |
| G12 | The public numbers are true | `cargo xtask readme-claims` (step 4) exits 0 on data from the clean-machine run of L2 row 23 |
| G13 | The notes state the limits | every row marked **N** below appears in "Known limits" of `docs/release/0.2.0-notes.md` (`grep -c` of each id's phrase; the check is the reviewer's, one by one) |

### Reading the test and round-trip results

**G2.** On the release host, run this from the repository root on the release commit. The original grep counted example strings in the test scanner and included the tests reserved for release.

```sh
git grep -hE '^[[:space:]]*#\[ignore' HEAD -- 'crates/*.rs' 'xtask/*.rs' |
  awk '{n++} /"release:/{r++} END {print "total", n, "release", r, "other", n-r}'
```

At `270597329` the counts were 267 total, 220 release and 47 other. Compare with that baseline and account for every new or removed ignore. Neither the total nor the other count may grow. Check the release test runner's per-crate results against the release inventory. Investigate any missing tests or empty results. Record desktop outcomes separately in L2 row 17. Running a desktop test does not remove its ignore attribute.

Keep the unfiltered Windows workspace test log and reconcile its ignored tests by name and reason. The source count above covers literal attributes only. On both the baseline and `9252ab8a6`, the `cases!` macro in `crates/engine/src/database/tests_odbc_files.rs` generates another three ignored tests for each of `sqlserver` and `sqlserver_dsn`. At `9252ab8a6`, 266 literal attributes plus these six cases match 272 ignored tests in the log. Of those, 222 are reserved for release and 50 have other reasons. Recheck macro expansions and platform conditions if the numbers change.

**G4.** Use the full corpus with `KELVIN_CORPUS_ROOT` unset and no path filters. Record separate results for syntax, PCB and footprint models, schematic and symbol models, and projects. The syntax pass only reads and reprints S-expressions. It cannot verify an editor save. Retain the model reports with counts for exact matches, KiCad re-saves, pointer order, masked identifiers, rejections, differences and errors where applicable. Missing coverage, differences or errors must be investigated before sign-off.

## The limits table

Decision: **N** = state in the notes' Known limits; **G** = closed by a gate above; **F** = a fix or a feature that another package owns (the router, AX, fab, perf and dialog packages of the other writers): not decided here, the table says only whether the release should wait for it (**F!** = wait, **F** = does not wait); **X** = internal or cosmetic, no mention. "Notes today" says whether the 0.2.0 notes already state it. Rows that are in L1, L2, O1, O2a or O3b are not repeated.

| id | one line | decision | notes today |
| --- | --- | --- | --- |
| KNOWN-02 | Skew matching not done | N | yes ("Not covered by the autorouter") |
| KNOWN-03 | Track and via sizes by rule area not applied | N | yes |
| KNOWN-04 | Two branches of one net can cross | N | yes |
| KNOWN-05 | Router figures predate the final length-tuning fixes | G (rerun in L2 row 23, then edit the table) | yes, worded as "shortly before" |
| KNOWN-07 | Delay rules give no window | N | yes (checked, not tuned) |
| KNOWN-08 | Per-net `spec` not shown before a run; neck marker stays | F | no |
| KNOWN-09 | Jetson route 3 to 4 minutes; two boards do not fully route | N | partly (Jetson 209 s, "6 of 8") |
| KNOWN-11 | `U1.2` pad anchor ambiguity | F | no |
| KNOWN-20 | An attached `do` on a board with over 1,000 errors of one rule cannot save without `verify: "none"` | N | no |
| KNOWN-21, 22, 131, 132 | Attached edit and rules fingerprint gaps | F! (security-adjacent: a user edit between check and save goes in unchecked) | no |
| KNOWN-23 | `do` runs the full DRC twice per call (4.6 to 7.5 s on Jetson) | X | no |
| KNOWN-24 | 50 commands unreachable from the four-tool surface | N | no |
| KNOWN-25 | `sim.*` closed to attached agents | N | no |
| KNOWN-26, 27, 28 | Agent loop speed on big boards; UI thread; reopen per `kelvin ax` call | X | no |
| KNOWN-30 | Agent efficiency target missed (0.63x against 0.5x) | X | no |
| KNOWN-31 | `find` and `check` rows missing fields; 108 KB netlist | F | no |
| KNOWN-34 | GND via committed as VCC after a zone rename (kept as exact port, edit warns) | X | in `docs/deviations.md` |
| KNOWN-35 | Barcode physical-clearance gap | X | no |
| KNOWN-36 | Region DRC 5-seed heavy-board runs | G (G4) | no |
| KNOWN-40 | An attached agent can make Kelvin contact a library host | N (privacy: the project says "sends no usage data") | no |
| KNOWN-41, 43, 44 | Planted hard link, outside worksheet, connect flood | X | no |
| KNOWN-45 | HTTP client deadlines; plugin hash-to-import gap | N (trusted plugins can be swapped between hash and import) | no |
| KNOWN-46 | Python plugins are not sandboxed | N | partly (design docs) |
| KNOWN-65 | Zone-fill toast on every DRC; idle redraw in Assign Footprints; unnamed accessibility control | F | no |
| KNOWN-67 | No persistent off switch for guides | X | no |
| KNOWN-74 | A failed local-history commit is not reported | N | no |
| KNOWN-91 | Studio's "Follow plot settings" hides the mask on some boards | N | no |
| KNOWN-92 | VRML black body without stackup; depth of field not done | X | no |
| KNOWN-95 | Zone refill targets missed on Jetson (3 to 4 s) | X (no claim made) | no |
| KNOWN-97 | DRC per-edit target missed; panel DRC 1.36x slower than KiCad loaded | N (the scoreboard's "138 of 138" excludes panel DRC; say so) | no |
| KNOWN-98 | Memory above target (schematic tab, scene copy) | X | no |
| KNOWN-102 | Open about 1 s on Jetson, scene preview not merged | X | no |
| KNOWN-104 | A killed export can leave a partial file under its final name | owned by package S1d (atomic writes); the notes need no line once S1d is merged | no |
| KNOWN-105 | Quit waits for running exports | X | no |
| KNOWN-110 | Loose schematic saved without a project loses bus aliases | N | yes (warned) and in deviations |
| KNOWN-111 | Old-format and GUI-only open fix-ups not compared with KiCad | N | no |
| KNOWN-112 | Real-project corpus: 47 rare differences, `limits/bus_vector_huge` | N | no |
| KNOWN-113 | Review Changes misses some changes; 67 files not loadable by the diff | N | no |
| KNOWN-115 | Parts import: wrong source data; `undo` leaves library files | N | no |
| KNOWN-116 | First import of a hard part takes 9.8 s | X | no |
| KNOWN-121, 122, 123, 125 | By design or pixel-level or kept ports | X | deviations where needed |
| KNOWN-124 | A dozen dialogs differ visibly from KiCad's (pad properties, track and via sizes, import options) | F | no |
| KNOWN-130 | Stackup presets exist as a command and not as a picker in Board Setup | F (a feature of "Order a board"; the notes must not say the window has it) | check the notes' wording |
| KNOWN-133 | `vcs.*` and `library.items` reach for the network and the repository for an attached agent | F! with KNOWN-40 | no |
| KNOWN-134 | External Python scripts go to the shown tab | N | no |
| KNOWN-135 | A backup failure at quit reaches stderr only | N | no |
| KNOWN-136 (rest) | History commit failure silent; backup rollback after a full disk; reset keeps dialog values until restart | N; the library-table `.bak` is O1 | no |
| KNOWN-143 | A route placed through MCP can ignore connector keep-outs | F | no |
| KNOWN-145 | `ax review` has six checks tuned to three demos | N (do not describe it as a general audit) | check the notes' wording |

Counts, checked by a script over the three tables: this table holds 59 ledger rows; L1 holds 17 (12 fixes or document rows and 5 closed in code); L2 holds 31; O1, O2a and O3b hold KNOWN-136 (library tables), KNOWN-73, KNOWN-32 and KNOWN-72. Together with KNOWN-01, which L1 fixes and L2 checks by eye, that is all 110 rows. KNOWN-100 is G12 here as well as L2 row 23; KNOWN-94 is L2 row 23.

## Proof

- Before step 1: `cargo xtask scene-honesty` does not exist; run the audit's `md5` of `snaps/light/welcome.png` and `welcome-first-run.png` to show they are equal. After: the new check fails on that pair until O2b, and a stale `scene-twins.txt` line fails.
- Before step 2: there is no way to learn that a package draws a blank window; the notes say so ("Nobody has used the Windows or Linux build in a window yet"). After: `linux.sh` on any Linux box prints pass or a symptom; the Windows and Mac scripts do on the owner's desktop.
- Step 3: `xtask/ax-jobs/run.sh j2` on a fresh checkout reproduces a routed `pic_programmer` with 0 DRC errors (the audited result).
- Step 4: change one number in a scratch copy of the README and the check fails.
- Reviewer sees: a PR text that lists each new check's command, its runtime, and its first output; `scene-twins.txt` with every line carrying a finding id; the notes section with one line per **N** row.

## Out of scope

Fixing the rows marked F and F!. The first-run packages (O1 to O3). The human rows (L2). The release packaging itself (signing, installer, upload).

## Owner decisions

1. The F! rows (KNOWN-21, 22, 131, 132, 133 and 40): do they block the release? Recommendation: KNOWN-21 and 132 (a user edit or a rule change passing an agent's save unchecked) block, because they can write an unchecked board; 40 and 133 get a line in the notes and a default off for network reach of `library.items` if that is a one-line change. Default if no answer: all six are stated in the notes and do not block.
2. G10's cost (about $4.50 per run, owner's agent logins): run once per release candidate. Default: yes.
3. Whether scene hashes may be compared across machines (font and GPU differences): recommendation: no, the check compares scenes within one run on one machine. Default: no.

## Dropped

none. Not verified: no command here was run. The `--smoke` assertions (color count 8, 10 s, 60 frames) are my proposals; the executor measures a normal run first and sets thresholds with margin. The count of scenes (about 1,200) is from the audit's `build/screens.json` size and `ui/scenes.txt`; the run time of the scene check is an estimate. The audit's cost and time figures for the three agent jobs are from `ax-transcripts.md`.
