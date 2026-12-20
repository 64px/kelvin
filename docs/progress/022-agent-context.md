# 0.2.2 lane agent-context

Plan: `docs/plans/2026-12-20-0.2.2.md` section 5 (kept outside the branch); ranks 5 and 6 of `docs/plans/2026-12-18-attach-agent-efficiency.md`. Branch `022-agent-context`, PC seat `seat-router`. Evidence folder: `~/kelvin-build/022/agent-context/` (build and break logs, `bench-after*.replies.json`, `grid_sizes.py`, `breaks.py`).

## Done

1. `render {look: "grid"}` (`crates/engine/src/ax/grid.rs`, `crates/ax/src/ax/picture/look.rs`): a character map of the board, at most 288 cells, one character per square cell (`#` part, `k` keepout that forbids tracks or footprints, `1` to `9` unrouted connections crossing the cell, `.` free), then the free rectangles and keepout boxes in mm. Same `box` and `focus` arguments as `look: "text"`. `format: json` returns the same data as fields.
2. Shorter edit replies (`crates/ax/src/do_tool.rs`, `do_tool/receipt.rs`, `do_keys.rs`): the unsaved files are named once until they change or a save clears them; a check block carries `coverage` and `library_checks` only when they differ from the last check of that kind and scope in the session; a text `check` reply carries no `took_ms` (JSON keeps it). The tool and instruction text is byte-stable except the `render` line (below).
3. A warm Claude in the Agent Bar (`agentbar/{agents,run,mod}.rs`): Claude starts with `--input-format stream-json`; an answered run is kept as `Bar.warm`, the next message goes to the same process, the same attach connection and the same prompt cache; the process closes its own input 5 minutes after its last answer (never while a turn runs). Codex and Droid cannot keep an input open and start per message as before. A new conversation, Stop, another agent, another project and a dead process start a fresh process that resumes the saved session.
4. `.kelvin/intent.toml` (`crates/plugins/src/intent.rs`): `fab`, `rails`, `critical_nets`, `high_speed_nets`, `locked_parts`, `notes`. `open` and `summary` show it (`intent`, or `intent_problem` when it does not parse); `kelvin.intent()` reads it, `kelvin.intent({...})` replaces the keys it names and writes it (rolled back with a throwing run, never written by a preview, refused through a symlinked `.kelvin`). No KiCad file is read or written.
5. Text pin: `xtask/checks/agent-text-hash.txt` now `a9d08bba...`, tools/list 3,440 B (ceiling 3,450), instructions 1,206 B, always-on 4,646 B (ceiling 4,700); reason line in `docs/ax/text-changes.md`.
6. Four entries in `docs/deviations.md` (all Kelvin-only features, none a change to a KiCad behaviour): `render` `look: "grid"`; `.kelvin/intent.toml` and `kelvin.intent()`; a Claude agent in the Agent Bar stays up between messages; `do` replies name the unsaved files, the check coverage and the library check once.

## Numbers (debug build on the PC seat, 2026-12-20)

- `look: "grid"` bytes on the 18 corpus demo boards (`grid_sizes.py`, MCP reply text): 201 to 585, 63-part `pic_programmer` 513, `complex_hierarchy` (68 parts) 516, `jetson-agx-thor-baseboard` (1,125 parts) 585. Same boards, `look: "text"`: 809 to 9,667 (`pic_programmer` 4,428). Over an attach session on `pic_programmer`: grid 513 B, text 1,159 B, PNG 38 to 167 KB.
- Edit replies, `cargo xtask bench-attach` scenario `pic_programmer` (same saved board sha256 `80bed39f...` before and after): first move 492 B before, 493 B after (it names the unsaved file once); later moves and placements 459 to 463 B before, 292 to 296 B after; save 459 B before, 365 B after. Median edit reply 461 B before, 295 B after. Text tokens of the 15 steps 2,922 before, 2,733 after.
- Agent start per message, real Claude CLI on the Mac, haiku, no tools, stream-json: a fresh process answers in 1.01 to 1.22 s (median 1.03 s, n = 5; the process is gone after 1.59 to 1.88 s). A kept process answers its second and third message in 0.66 to 1.0 s (median 0.72 s, n = 10). That is 0.3 s less per message with a trivial prompt; a real run also saves its MCP server start and keeps the prompt cache.
- Kelvin side of a start: `kelvin mcp --attach` initialize 10 ms, tools/list 0.5 ms (debug build): the saving is the agent program, not Kelvin.
- Finding that corrects the plan: the GPU and snapshot caches (`Views`) are held by the app (`Agents`), not by the `kelvin mcp --attach` child, so they already survived across Agent Bar messages. What a respawn dropped was the child's `Keys` (last check, told-once state, rule offer) and the agent's own prompt cache. Both now live as long as the warm process. First render in a session 10.9 to 12.6 s, second 148 to 184 ms, in one attach session (app-held cache).

## Tests and break checks

Each new test was seen failing with one changed line, then the line was restored (`~/kelvin-build/022/agent-context/breaks.py`, logs `breaks1..4.log`):

| Test | Break | Result |
| --- | --- | --- |
| `grid_cells_sit_where_the_parts_the_airwire_and_the_keepout_are_in_millimetres` | cell crossed when the airwire's box touches it (no segment test) | fails at cell 4,2 |
| `the_grid_of_a_sixty_part_board_stays_under_six_hundred_bytes` | cell caps 24 x 16 x 288 raised to 80 x 50 x 4000 | fails at 3,462 bytes |
| `a_script_keeps_the_intent_beside_the_project_and_no_kicad_file_changes` | `shown` shows nothing | fails (summary has no intent) |
| `a_broken_file_is_named_not_trusted_and_a_patch_that_would_break_it_is_refused` | the length/shape check of a patch removed | fails |
| `a_throw_after_the_write_puts_the_file_back_and_a_preview_never_writes` | `written.provisional` removed; then `reach.dry` removed | fails both times |
| `the_unsaved_files_are_named_once_until_a_save_clears_them` | the told list never stored | fails |
| `coverage_and_library_checks_are_told_once_until_they_change` | told every time | fails |
| `a_second_message_goes_to_the_same_agent_process_and_the_same_attach_session` | `warmed` never matches | fails |
| `a_new_conversation_does_not_reuse_the_warm_agent` | `new_conversation` keeps `warm` | fails |
| `an_agent_left_idle_closes_its_own_input_and_exits_but_a_busy_one_is_left_alone` | busy guard removed; then input never closed | fails both times (first run of the first break passed the old test, so the test now sends a third message after the long turn) |

Existing tests updated: `claude_and_codex_streams_give_the_session_and_the_answer`, the stand-in agent end-to-end test (it stops the warm agent before the second message and drops it before it removes its folder), the `Launch` tests (`keep`), `StopAgent` enabled state. Dropped: a deterministic `rule_id` (an existing test pins that a rule id never carries to a new session).

## Gates (once, on seat-router)

- `cargo check --workspace --all-targets`: finished, no errors.
- `cargo xtask comments` 0, `dead-pub` 0, `dup-fn` 0, `swallow` 0, `test-bar` 0 (after the idle test dropped its sleep of 1 s or more; the first run named it), `agent-text` ok (hash `a9d08bba...`).
- `cargo xtask theme-check`: 1 problem, `viewer3d/viewports.rs` "whole design 1", a file this lane did not touch (not run on the base commit, so not proven pre-existing).
- `python3 ~/kelvin-build/021-size-check.py`: 0 over (`do_tool.rs` and `host.rs` were pushed over 1,000 lines by the first version and were cut back to 998 and 1,000).
- Targeted tests, last run: engine `ax::tests::grid` 2 passed; plugins `intent::` 3 passed; ax `do_tool` 70 passed (includes `receipt` and the told-once tests); app `shell::agentbar` 23 passed, 2 ignored (interactive); app `shell::attach::practice_tests` passed twice after one failure under load (10 s wait while `pic_programmer` took 6.5 s to open).
- Build dir `C:/kelvin-build/target-v02-seat-router`: 6.1 GB, shared by the seat; drive C 45 GB free.

## Snapshots judged

Existing scenes, 1440x900, rendered on the PC and viewed (`~/kelvin-build/022/agent-context/snaps/`): `agent-bar-history.png` (answered run, the state in which a warm agent idles), `agent-bar-working.png`, `agent-bar.png`. No rendering code changed in this lane. The bar sits at the bottom centre of the canvas, text is legible, nothing clips. The title bar shows no presence chip while the bar is open (it is hidden then); with the bar closed, a warm idle agent shows the existing "Attached" chip. No scene shows that closed-bar state.

## Not done, and not proven

- No `@handle`/`since:` state handles and no `rev/moved/copper/opens/drc_delta` block from the plan: the edit reply keeps its current fields and drops what repeated. Median 295 B against the plan's 200 to 450 B.
- Codex and Droid are not warm: neither has an input that stays open.
- No scene shows the warm idle state itself: a warm agent keeps the existing title bar chip "Attached" (an attached session that is not working) for at most 5 minutes after its answer. `scene_table.rs` is at its size limit, so no scene was added.
- The 5-minute idle limit, the single process kept per Agent Bar and the memory of an idle agent (a Node process, about 200 MB) are a decision recorded in the deviation entry. A user who does not want it can press Stop.
- `.kelvin/intent.toml` is advice only: nothing refuses an edit because of it. Comments in a hand-written file are not kept when `kelvin.intent({...})` rewrites it (the header says so).
- Windows only for the PC runs; the warm-process tests ran there. The warm path was not run on macOS or Linux (the code has no OS branch except the existing job object).
- The 18 corpus boards are the demos folder; `qa/data` boards were not measured.
