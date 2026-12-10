# Release 0.2.0, group S-2 (Plugins, API and bad input)

Lead: Sonnet 5.5, thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A1eba2ca9-6fb1-4994-9de3-4c2bdc1577da`. Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Integration branch `int/S-2` (worktree link `~/Honey/kelvin-wt/int-S-2`), base `737c7623b`. Seat: `seat-eng` (shared with S-1).
Started 2026-12-09 22:53 by `date`.

## Packages

Lane task id: `node:delegated-task:command%3Amcp%3Ac622d5d7-aa57-45f6-a204-753fdb12bd2a%3Adelegate-task%3As2-lane-<id>-1` (child thread: the same with `thread:` for `node:`).

| Package | Builder | State | Branch | Batch |
| --- | --- | --- | --- | --- |
| S3a | lead | handed over | int/S-2 | 1 |
| S3b | Ember | accepted; lead fix (pipe reader); in batch 2 | t3/S3b | 2 |
| S3e | Ember | accepted; in batch 2 | t3/S3e | 2 |
| S3f | Ember | lane started 22:58 | t3/S3f | |
| S4a | Ember | handed over | t3/S4a | 1 |
| S4c | Ember | lane started 22:58 | t3/S4c | |
| S5a | Ember | handed over | t3/S5a | 1 |
| S5b | Ember | handed over without DLG-12 | t3/S5b | 1 |
| S3c | Ember | accepted; lead fixes (empty id, item settings); after-run in batch 2 | t3/S3c | 2 |
| S3d | Ember | started 02:02 from int/S-2 (S3a not yet verified) | t3/S3d | |
| S4b | Ember | waits for S4a and S4c | | |
| S4d | Ember | waits for S4c | | |

Hand over early: S3a (A7c, R0e through S3d), S5b (U1a of U-1), S3f (A4a).

## Decisions

S3a:
- A project plugin is reloaded from disk before the trust check, not after it as the package orders the steps: a stale manifest decides whether trust is needed, so an edit that adds `network` would run unchecked.
- PLUG-07 (adopt kills a running run) does not reproduce by reading: the worker pool held only idle workers, and a running worker was not in its map. The pool is gone; no test was added, since none could be seen failing.
- A project plugin's live preview waits for its first Run (beyond the package): the preview runs plugin code with no click.
- `kelvin.summary({of})` takes a part, pad, net, symbol or id, not a document name; the permission follows what `inspect` returns.
- A trusted project plugin's line shows all its permissions; a Python one says it is not sandboxed.
- The consent block lists permissions in the panel body with the buttons in the footer.
- Scene names use hyphens: `plugin-consent-js`, `plugin-consent-python`, `plugin-project-trusted`.
- Four Python tests that only checked the pool were removed.
- `apply` with `preview: true` now needs read permission on every document in its diff (it checked nothing before).
- Left as is: project settings queries (setup, variants, history) have no permission of their own.

S3a, the document each host operation can return:

| Operation | Document | Gate |
| --- | --- | --- |
| `query` | by the query's `ReadScope`; item queries by the item's document | `query_needs`, result filtered by `within` |
| `apply` | documents in the diff | write per document; preview: read per document |
| `items` | per document asked | read per document |
| `parts` | per kind (footprints board, symbols schematic) | read per kind |
| `pads` | board | `board.read` |
| `properties`, `item` | the item's document | read of that document |
| `report` | DRC board, ERC schematic | read per report |
| `summary` | board and schematic | keys filtered by permission |
| `find` | by kind | `find_needs` |
| `near`, `drc_local`, `stitch_plan`, `pours`, `outline`, `zones_at` | board | `board.read` |
| `export_*` | board | `board.read` + `files.write` |
| `panel_plan`, `panel_write` | board | `board.read` (+ `files.write`) |
| `datasheet` | a file | `files.read` |
| `part_import`, `part_create` | writes files | `network` + `files.write`; `files.write` |
| `blender_open` | writes files, opens a program | `programs.open` + `files.write` |
| `commands`, `help`, `selection`, `plugins`, `mark`, `release`, `rewind` | no design data | none |

## Open

02:29 to 02:34: win-pc dropped off the network; it is back. seat-eng is the seat, the Mac seat is overflow after 10 busy minutes.

Batch 1 handed over 05:30. int/S-2 = S3a, S4a, S5a, S5b + lead fixes + v02. After the v02 merge: build of engine, plugins, ax, api, app tests ok; plugins 127, ax 4, app 67 passed; checks comments, dead-pub, test-bar, dup-fn, swallow exit 0; file-size and theme-check fail only on files v02 itself fails (`palette/menu.rs`; grid budget of six v02 files).
DLG-12 (S5b step 5) is not delivered: the canvas cannot be reached behind a modeless dialog's modal scrim.

S3b in batch 2:
- `nng.rs` Windows `read_exact_deadline` waits for a whole 16 KiB chunk in a pipe with a 4096-byte buffer, and loops to the deadline when the peer is gone (`PeekNamedPipe` fails). Add a test that sends a body in small writes; read what is available and return the peek error.
- For the orchestrator: two deviation entries in `docs/deviations.md` (per-connection commits, 256 MiB cap) are proposals.

S3e in batch 2: run the regression names in done/S3e.md, and see the leaving test fail with `shutdown_plugin_processes` removed from `leaving::left` (not yet seen under its own break).

Batch 1 (01:5x): int/S-2 = v02 `d66245078` + S3a, S4a, S5a, S5b + lead fixes `f58905a0d`. One seat run: tests, six scenes, checks, breaks. DLG-12 step 5 is taken out until the click proof answers.

S4a review:
- Fix at batch: `pcb_array.rs::options` keeps an unused `_commit` parameter.
- Break in the batch the tests the lane never saw fail: huge table (drop the cell cap), length (cast), translate (flip the inside test), no-default (a bad default).
- For the orchestrator: a 10,000-place array did not finish in 18 minutes (`reannotate_duplicates` is quadratic), so the package's cap does not keep the command answering. Position X/Y through item properties is still unchecked (S4b).

S5b review (fix at batch 1):
- `applying` only dims the fields; the package asks for disabled. Make them `inert()` while applying.
- `footer` match is left unindented inside an `if`; make `applying` a match arm.
- `refill` repeats `engine_send`'s own synchronous path; drop `dialog_change`.
- DLG-12: the palette scrim is modal, so a click on the canvas closes a modeless dialog and the finding's trigger cannot happen. The lane's rule lets keys such as Delete act behind the dimmed scrim when nothing has focus. Prove the click in the batch, then drop step 5 and tell the orchestrator.

S4c: lane ended its turn while waiting for the seat (00:00); sent back with an instruction to wait in the turn.

README item for the 0.2.0 release pass (left out of v02, public text waits): in the Agents section, after the `kicad-cli` command-line sentence, add "Lengths and coordinates are whole nanometres and must fit 32 bits; a move may not take an item past about 1 m from the origin."

## Batch 2 (07:00)

int/S-2 = S3b, S3c, S3e + lead fixes + v02 `c6e5a775f`. After the merge: workspace check ok; api 36 and 8, plugins 130, ax 4, app 52 passed (the app filter passed four runs in a row before the merge and one after); comments, network-check, dead-pub, file-size, dup-fn, swallow, test-bar exit 0; agent-text ok on v02's pin `1b6940d7`. theme-check fails on frame-budget lines that v02 `c6e5a775f` itself carries.
Breaks seen failing: range cast, distance cast, delete echo, random container id, empty id, whole-chunk pipe read, leaving without the kill, serial accept loop, no swap-back after a panic.
Lanes: S3d implemented on t3/S3d, finishing its proofs; S3f and S4c running; S4b waits for S4c, S4d after S4c.

## Batch 3 (08:3x)

Orchestrator rulings: schematic handlers and InjectDrcError refuse with typed errors; a log line and notice when the API server cannot start (KiCad gives no second Windows instance a pipe either: `api_server.cpp` picks a pid name only when the socket file exists); Stop Plugin row and toasts rendered and judged; Unix process-group kill proven on seat-mac. S3f and S4c in. Open: S4c follow-up (zone_fill command and route verification still read the saved rules file), S3d, S4d; S4b after the S4c follow-up.

## Batch 4

S3d in, with the lead fixes in its record. Also: a schematic container or delete id that is not a UUID is refused; `a_stepped_run_blocks_nothing_and_can_be_cancelled` allows one hand-over for each of the script's two calls; the two tests that wrote a `.kicad_dru` after open now set the rules through `drc_rules.set`. The S4c follow-up is in: zone.fill and the route verification use the open design's rules. Plugins test scratch folders and the Python test cache are removed when the test process ends; the fixed-name `kelvin-protected-settings` folder stays. Open: S4d (lane done, review pending), S4b.

## Batch 5

S4d in, with one lead fix (the autoplace result goes through the app's own edit path). Open: S4b.

## S4b lane notes

S4b (Ember lane, `t3/S4b` from int/S-2): steps 1 to 10 implemented; record in `done/S4b.md`. Decisions and audit leftovers:

- ENGE-12: KiCad `IncrementString` returns false on a failed parse or a result below zero, and `RepeatDrawItem` then warns ("Label value cannot go below zero") and keeps the item with its text. Kelvin keeps that behaviour (the i64 parse and checked add only widen the values that succeed); refusing the repeat would be a deviation, left for the orchestrator in `done/S4b.md`. On width: KiCad's `long` is 64 bits on Linux and macOS and 32 bits on Windows; Kelvin uses 64 bits everywhere, the same result for every value below 2^31.
- `pcb_pad_primitives` width: the package says positive, but a filled primitive legitimately carries width 0 (existing custom-pad test), so the range stays 0 to i32::MAX as it was; only the point cast was unchecked and is fixed.
- `sch_grid` grid sizes are shared by four commands (`grid.snap`, label convert, align, drag align); all four declarations became `Length` so the one reader in `GridSizes::of` stays sound. `sch_label.rs`, `sch_align.rs` and `sch_drag/align.rs` are touched beyond the owned list for that reason.
- ENGE-15 was already refused by `settings_object` before the zone is added; the test pins it.
- Remaining `as i32` in `crates/engine/src/core` after the sweep, each safe: `args.rs` point casts (parse-checked), generator step and percentage casts (clamped to ±1000 and 0..100 first), range-checked choices in `setup/sch_formatting.rs` and `setup/sch_annotation.rs`, board-rules teardrop casts (clamped; the command path is validated), net and index counts, float angles (the cast saturates, never wraps), and internal report values in `pcb_route_auto.rs` and `stitch_vias.rs`. One more was not safe and is fixed: the drawing-sheet `increment_label` property cast.
- `zonesAt` documentation lives in `kelvin.d.ts` (consumed by `reference.rs`); that comment now says whole nanometres. The Python worker passes points through unchanged and needed nothing.

## Batch 6

S4b in, with one lead fix (the zero-area sum cannot overflow). All S-2 packages are handed over. Not delivered: DLG-12 (S5b step 5). For the orchestrator: ENGE-12 refusal ruling, footprint silkscreen graphics in the preflight.
