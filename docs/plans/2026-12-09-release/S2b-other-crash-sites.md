# S2b Other crash sites: render size, stale scene handles, API without a board, MCP input, busy tabs

| | |
| --- | --- |
| Track | Safety of the user's work (crash containment) |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group S-1 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. Five small, independent fixes; each has its steps and its check spelled out. The one mechanical change (46 call sites in the API) is guided by the compiler. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group S-1 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 600 changed lines (render size 40, scene handles 40, API 200, MCP loop 80, busy tabs 40, tests 200) |
| Depends on | S1e (shares `shell/workspace/mod.rs`) |
| Blocks | none |
| Owns | `crates/ax/src/preview.rs`, `crates/render/src/headless.rs` (size guard), `crates/render/src/scene.rs` and `crates/render/src/scene/moving.rs`, `crates/api/src/editor.rs`, `crates/api/src/pcb/*.rs` (the `board()` helper and its callers), `crates/cli/src/mcp.rs`, `crates/app/src/shell/workspace/mod.rs` (`why_busy`) |
| Shares | `crates/app/src/shell/workspace/mod.rs`: after S1e (which edits `ask_next` and `left`). No other shared file. |

## Outcome

- `kelvin render --symbol X --snap out.png --size 0x0` and `--size 99999x99999` exit with a one-line usage error and no backtrace. Sizes from 1 to 8192 on each side are accepted.
- A scene handle that outlives the scene it came from is ignored; moving it again never indexes out of bounds on the interface thread.
- A KiCad IPC request for a board that is no longer open gets an `AS_BAD_REQUEST` answer ("the board is not open"); the client connection stays up and the commit state of other clients is intact.
- `kelvin mcp` survives a line that is not valid UTF-8 (it answers with a JSON-RPC parse error and reads the next line) and answers JSON-RPC batches element by element.
- A tab cannot be left while a zone fill, ERC/DRC run, autoplace, library load or project open runs in it; the user is told why. No job is orphaned in a parked tab.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| REND-01 | S1 | `--size 0x0` or an enormous size crashes headless PNG export | `crates/ax/src/preview.rs:29 parse` (`--size` parsed to any `u32 x u32`), `:62 run`; `crates/render/src/headless.rs:25 png_of` (`expect`s), `:94 draw_frames` (`create_texture` with the raw size, `size.0 * 4`, `size.0 * size.1 * 4`); the limit that exists elsewhere: `crates/cli/src/render.rs:17 MAX_PIXELS = 8192.0` |
| REND-03 | S2 | Stale scene handles index `slots` unchecked and can panic the UI thread | `crates/render/src/scene/moving.rs:20 translate_all`, `:30 start_moving` (`self.slots[h.0 as usize]`), `crates/render/src/scene.rs:706 slot` (`self.slots[id as usize]`), `:742 slot_bounds`, `:870 is_moving` and `:876 set_moving` (`emphasis.items[id as usize / 4]`) |
| API-05 | S2 | `expect` on a missing board panics the request instead of returning an API error | `crates/api/src/editor.rs:56 push` (`expect("a staged footprint belongs to a board")`), `crates/api/src/pcb/mod.rs:58 board` (`expect("the board handler serves a board")`, 46 call sites in `crates/api/src/pcb/`), `:345 validate_document_internal` |
| AX-16 | S3 | The server dies on one invalid UTF-8 line and ignores JSON-RPC batches | `crates/cli/src/mcp.rs:38 serve` (`let line = line?;` ends the process on an `Err`), `:56 handle` (`request.get("id").cloned()?` is `None` for an array) |
| SHELL-10 | S2 | Tab switching is allowed while jobs run in the tab; the parked tab's jobs are not collected | `crates/app/src/shell/workspace/mod.rs:215 why_busy` (lists plugin, engine, saving, dialog only), `:406 poll` (parked tabs get only `autosave_tick`, `agent_events`, `agentbar::poll`); fields `checks.fill`, `checks.running`, `autoplace_run`, `library_load`, `opening` in `crates/app/src/shell/mod.rs` (`classified!` blocks, all `Tab`) |

Re-anchoring: all five hold in the live tree (read, not run). REND-03 stays "suspected": no path in the app that reaches a stale handle after a scene replacement was traced; the missing bounds check is certain, the trigger is not (see Not verified).

## How the code works today

**Render size.** `ax/preview.rs parse` accepts any `WxH`; `run` passes it to `render_png(&scene, &camera, size)`, which draws into a texture of exactly that size and encodes with `png_of(&rgba, size, ...)`. A zero or oversize extent fails inside `wgpu` or in the `expect`s of `png_of`. `cli/render.rs` has a limit for its own path only.

**Scene handles.** `Scene.slots: Vec<Slot>`; `Handle(pub u32)` is an index. The app captures handles when it starts a drag (`shell/tools/edit.rs`, `edit/carry.rs`) and replays `translate_all(&handles, by)` on every pointer move and `translate_all(&handles, -by)` to undo a preview (`engine_away.rs:154,324`). A rebuilt scene has its own `slots`.

**API.** `PcbHandler::handle` (`pcb/mod.rs:72`) routes by type name and calls handlers that call `board(engine)`, a function that unwraps `engine.design().board`. The server keeps its `PcbHandler` when the engine is replaced (`server.rs:97 handle_with`, `pcb/document.rs:130 handle_revert_document` replaces the engine in place). `Commits::push` (`editor.rs:48`) runs on EndCommit and also unwraps the board.

**MCP loop.** `serve` iterates `input.lines()`; `BufRead::lines` returns `Err(InvalidData)` for non-UTF-8 and `serve` returns it, which ends `kelvin mcp` with exit 1. `handle` takes one `Value` and returns `Option<Value>`.

**Busy tabs.** `workspace::show(index)` refuses a switch when `why_busy` is `Some`. The job state of a tab lives in its own `State`; parked tabs are not polled for it.

## Work, in order

1. **REND-01.** In `ax/preview.rs parse` reject a size with a side of 0 or above 8192 with `"--size needs WIDTHxHEIGHT with each side from 1 to 8192\n{USAGE}"` (parse error path already exists). Share the limit: move `MAX_PIXELS` of `cli/render.rs` into `kelvin_render` as `pub const MAX_PICTURE_SIDE: u32 = 8192` and use it from both (the CLI one is an `f64`; convert at its use). In `headless.rs`, at the top of `render_rgba_cameras` and wherever `render_png` builds its `size`, raise 0 to 1 (`size.0.max(1)`) so a zero from any caller cannot reach `create_texture`; do not add error returns to these functions. Reason: the app already clamps to 1x1 at every target creation (`frame.rs:13`, `compositor.rs:181`), so the same rule here matches the rest of the renderer.

2. **REND-03.** Add `fn knows(&self, handle: Handle) -> bool { (handle.0 as usize) < self.slots.len() }` to `Scene`. In `translate_all` return at once when any handle is unknown; in `start_moving` return `false`... careful: `false` makes `translate_all` fall back to moving each handle with `translate` (`moving.rs:~24`), so guard `translate_all` first and leave `start_moving` with a `debug_assert!` replaced by the same early return. Make `slot`, `slot_bounds`, `is_moving` and `set_moving` use `.get(...)`: `slot` returns `Placed` by value; return an empty `Placed` (layer 0, empty ranges) when the id is out of range only if no caller can then index `layers[layer]` out of range; otherwise make the callers check `knows` first. Prefer checking at the two public entry points (`translate_all`, `settle`) over changing the private helpers. Test: build a scene with 3 items, take a handle of the third, build a scene with 1 item, `translate_all` with the old handle must not panic and must leave the scene unchanged. What stays: handles that are valid behave as before; no generation counter (a handle that is in range but belongs to an older scene cannot be detected here; see Not verified).

3. **API-05.** Make the helper fallible: `fn board(engine: &Engine) -> Result<(&Path, &Board), ApiResponseStatus>` returning `Err(bad_request("the board is not open"))`. Let the compiler list the 46 callers and add `?` in each function that returns `Result<_, ApiResponseStatus>`. For helpers that cannot return an error (`project_name`, `validate_document_internal`) use `board(engine).map(...).unwrap_or_default()` or `.is_ok_and(...)`: `validate_document_internal` must return `false` without a board, so `validate_document` answers "the requested document ... is not open". In `editor.rs push` replace the `expect` with `let Some((_, board)) = engine.design().board.as_ref() else { return Err(bad_request("the board is not open")) };` and drop the staged state for that client (`self.commits.remove(client)` already ran above, so nothing leaks). Mind the mutex: the panic used to unwind while the callback mutex was held in `serve_pipe` (`crates/ax/src/cli/api.rs` or `server.rs`); after the change it never does.
   Check afterwards: `rg 'expect\(|unwrap\(\)' crates/api/src/pcb crates/api/src/editor.rs` outside tests; report remaining board-related ones to the orchestrator, do not fix them here.

4. **AX-16.** In `mcp.rs serve` read with `input.read_until(b'\n', &mut buffer)` in a loop (a `Vec<u8>` reused per line). Cap a line at `kelvin_ax::attach::MAX_LINE_BYTES` (4 MiB; `crates/ax/src/attach.rs:4`): longer lines get `-32600 "request too large"` and the rest of the line is discarded. `String::from_utf8(line)`: on `Err` answer `error_response(Value::Null, -32700, "the request is not valid UTF-8")` and continue. Empty and whitespace lines are skipped as now. In `handle` accept `Value::Array(items)`: an empty array gets `-32600 "empty batch"`; otherwise call `handle` for each item and write one array of the `Some` replies (nothing when all were notifications). Keep the signature of `handle` for single requests; add `fn handle_message(..) -> Option<Value>` that matches on the `Value` kind. `called()` (the panic catch with `session.recover()`) is unchanged.

5. **SHELL-10.** In `why_busy` (`workspace/mod.rs:215`) add, in this order after the existing cases and before the dialog case: `s.checks.fill.is_some()` -> "A zone fill still runs in this tab. Try again when it ends."; `s.checks.running.is_some()` -> "A check still runs in this tab. Try again when it ends."; `s.autoplace_run.is_some()` -> "The autoplacer still runs in this tab. Try again when it ends."; `s.library_load.is_some()` -> "A library is still loading in this tab. Try again when it ends."; `matches!(s.opening, Opening::Loading { .. })` -> "This tab is still opening its project. Try again when it ends." Return type stays `Option<&'static str>`.
   Decision: refuse the switch, do not poll parked tabs. Reason: a parked `State` has no canvas or frame; applying a fill or check result there (`keep_filled_zones`, the checks panel) would run UI refresh code on a hidden tab. The existing rules for plugins, engine commands and saving already refuse. The cost is that a long fill blocks switching; the job has a Cancel in the jobs list.
   Trap: `busy()` is also used by `shared::ask` (`shared.rs:150`) and `ask_next`'s `why_busy(s)` toast; both are fine with more reasons. `ask_before_quit` uses `activate`, not `show`, so quitting is not blocked by this.
   What stays: the "The project was left, so the running fill was stopped." toast in `forget_work_beside_the_frame` is now only reachable by a real project close.

## Proof

| Finding | Reproduction before | After |
| --- | --- | --- |
| REND-01 | `kelvin render --symbol Device:R --snap /tmp/x.png --size 0x0` (use the scratch directory), `--size 99999x99999`, `--size 8192x8192` | exits 1 with the usage line for the first two; no panic text; `8192x8192` and `1x1` write a PNG of that size. Before: panic backtrace. |
| REND-03 | Unit test as in step 2. Before: index-out-of-bounds panic. | no panic, scene unchanged. |
| API-05 | Test with `ApiServer`: `BeginCommit`, `CreateItems` a footprint, replace the server engine with one without a board (`Engine::empty` as in `core/mod.rs:779`), `EndCommit`. Before: no response (EOF). | an `ApiResponse` with `AS_BAD_REQUEST`, the next request on the same connection works. |
| AX-16 | `printf '\xff\n{"jsonrpc":"2.0","id":1,"method":"ping"}\n' \| kelvin mcp`. Before: exit 1, no output. | two lines out: the -32700 error and `{"result":{}}`. A batch `[{"jsonrpc":"2.0","id":1,"method":"ping"},{"jsonrpc":"2.0","id":2,"method":"ping"}]` returns an array of two replies. |
| SHELL-10 | Test: put a `Run` into `s.checks.fill` (or build an `autoplace::Running`/`library_load` stand-in that the existing tests already construct), `workspace::show(s, 1)` with two tabs. Before: the switch happens. | `show` returns `false` and a "Not now" toast carries the text. |

New tests (kind; each seen failing with the named change reverted):
- `an_oversized_or_empty_render_size_is_a_usage_error` (`ax/preview.rs` tests): pins REND-01.
- `a_stale_handle_moves_nothing_and_does_not_panic` (`render/scene` tests): pins REND-03.
- `a_commit_for_a_board_that_vanished_is_a_bad_request` (`api` tests): pins API-05; also guards a contract of the IPC API.
- `a_line_that_is_not_utf8_gets_a_parse_error_and_the_next_line_is_served` and `a_batch_is_answered_element_by_element` (`cli/mcp.rs` tests): guard the MCP API contract.
- `a_tab_with_a_running_fill_cannot_be_left`: pins SHELL-10.

## Out of scope

- The engine worker panic and thread-start failures: S2a.
- Whether `Handle` should carry a scene generation: not done; the bounds check is the fix.
- Other `unwrap`/`expect` in `crates/api` (46 board sites are covered; others reported only).
- Polling parked tabs for results.

## Owner decisions

None. Default taken: refuse the tab switch while a job runs.

## Dropped

| Id | Why |
| --- | --- |
| REND-02 | The finding says the app asks for `TIMESTAMP_QUERY` features unconditionally and device creation fails on adapters without them. The runtime does not require them: `vendor/rune/src/render.rs:502-504` builds `optional_features` from the compositor's features and requests `required_features = adapter.features() & optional_features`, so a feature the adapter lacks is not requested. `vendor/rune/src/platform/web.rs:403` does the same (`adapter.features() & features`). `crates/app/src/canvas/timer.rs:79-83` already returns `None` when the feature is missing, so timing switches off. The audit marked it "suspected because the rune side was not in this worktree"; the rune source is in `vendor/rune` in the live tree and contradicts it. No change. |

Not verified: whether any caller can reach `translate_all` with a handle of a replaced scene (the drag state in `shell/tools/edit.rs` may already be cancelled when the scene is swapped; the executor reads `edit.rs` around `m.handles` and `carry.rs:89` and writes what it finds in the progress file); the exact limit of the user's GPU for 8192 square pictures (the CLI path already uses 8192); that no other caller of `render_png` passes a size from user input.
