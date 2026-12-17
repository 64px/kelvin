# S-IPC-02, S-IPC-10, S-IPC-11, S-PY-11: handoff

Status: written on the Mac. **The Rust is not compiled. No gate has run. Nothing has run against KiCad.** No file under `D:/kelvin` was touched and no existing check was removed or loosened.

## What changed

| Entry | Files | What it does |
| --- | --- | --- |
| S-IPC-02 | `xtask/src/api/golden.rs`, `golden_record.rs`, `api.rs` | `api-compare` compares Kelvin's replies with KiCad's recorded ones under `D:/kelvin/oracle/ipc/<board>/`. An `#[ignore]` test records them. |
| S-IPC-10 | `xtask/src/kipy.rs`, `kipy_calls.py`, `api/client_script.rs`, `api/document_script.rs` | 13 new kipy calls, a list of handled requests that kipy never sent, `kipy --corpus`, and 5 of the 6 kipy-only requests in the corpus script. |
| S-IPC-11 (and `GetNetClassForNets`, the sixth) | `xtask/src/api/pairs_script.rs` | Compares each request with the `KelvinQuery` that answers the same question. |
| S-PY-11 | `xtask/fixtures/pcbnew/helpers.py`, `pcbnew_compare.rs`, `main.rs` | `cargo xtask pcbnew-helpers`: 54 helpers, 243,313 cases, KiCad's `pcbnew` against Kelvin's. |

## Limits

### S-IPC-02

- **The goldens cover 15 of the 70 KiCad messages, on 2 boards**: the read-only script `run_script` (`GetVersion`, `Ping`, `GetOpenDocuments`, `GetItems`, `GetItemsById`, `GetNets`, `GetItemsByNet`, `GetItemsByNetClass`, the enabled layer, layer name, origin, title block and variant reads). Geometry, connectivity, settings, commit, selection and the other scripts still compare only with Kelvin's own expectations. The entry stays open for them.
- No golden exists yet. Until one does, `api-compare` prints `KiCad goldens: none under …` and its result is the same as before.
- The entry says to drop Kelvin's own expectations for KiCad messages. They are kept: the goldens are an extra check.
- Normalised before the diff: the token and the project path of `GetOpenDocuments`. Nothing else. The first comparison may show encoding differences that need one more rule.
- The recorder assumes three things that only a run can confirm: `pcbnew.exe` accepts a copy of the private settings with `api.enable_server` set, it listens at `%TMP%\kicad\api.sock`, and it accepts an empty token. It opens a board copy in `TMP`, never the corpus.
- It refuses to overwrite an existing golden folder. Move the folder away by hand to record again.
- The mutation in the entry (reorder `GetNets`) cannot be tried before the goldens exist.

### S-IPC-10

- kicad-python 0.8.0 is not installed on this Mac, so I could not check which messages it ships. A call whose message is missing prints `UNAVAILABLE`, is not counted, and does not fail the gate. Its name then appears in the `not sent` list. So the gate can pass with requests uncovered: read that line.
- The calls use `board._kicad.send` and `board._doc`, as `pcbnew/_session.py` does.
- The handled list is a text scan of `crates/api/src` for match arms. It found 70 names with the same rule run in Python. `Kelvin*` messages are left out.
- `kipy --corpus` has never run. It takes only boards with two nets, two tracks, a pad and at most 4,000,000 bytes, and prints how many it leaves out. Other calls in the list can still fail on small boards. Triage those before it counts as a release gate.
- `SaveDocument` runs only on boards up to 300,000 bytes, like the rest of `document_script`.

### S-IPC-11

- Compares variants, net classes (three pairs) and bounding boxes of board-level shapes. Footprint shapes are not compared. Bezier curves are skipped: `pcbnew` computes their box in Python and sends no query.
- Net class fields that the protobuf message lacks (`uvia_*`, `line_style`, `tuning_profile_parent`) are not compared.
- It adds a variant to the server's board in memory, so it runs last for each board.

### S-PY-11

- Only the Kelvin side has run, on Python 3.14 with the pure submodules loaded without kipy (not the whole package): no helper absent, no difference against itself.
- Mutation run here: `KiROUND` changed to banker's rounding gives 1,892 of 10,000 `KiROUND` cases different. This proves the diff, not parity with KiCad.
- Expect real differences on the first PC run (inference, not observed): Kelvin's `KiROUND` does not clamp to the `int` range, and the cases pass floats to helpers that SWIG may type as `int`. Fix the package, or record a deviation; do not narrow the inputs to get a pass.
- KiCad's Python may crash or raise a dialog on a C++ assert. The report names the last case that answered.
- Layer and type helpers run over their whole small domain, not 10,000 random inputs.
- `EDA_ANGLE`, `VECTOR2I` and `BOX2I` methods are not covered.

## PC proof (parent)

Set `CARGO_TARGET_DIR`, `TMP`, `TEMP` and `KICAD_CLI=D:/KiCad/bin/kicad-cli.exe` for the stream.

```sh
cargo check -p xtask --all-targets
cargo build --bin kelvin
cargo xtask api-compare
cargo xtask kipy
cargo xtask kipy --corpus
cargo xtask pcbnew-helpers
cargo xtask test-bar && cargo xtask file-size && cargo xtask swallow && cargo xtask dup-fn && cargo xtask dead-pub && cargo xtask comments && cargo xtask kicad-cli-check
```

`xtask/src/api.rs` is 985 lines; the limit is 1,000.

The recording opens a `pcbnew` window, so an agent must not run it (rule 31). The user runs, from the desktop session (not added to `run-interactive-tests.cmd`):

```sh
cargo test -p xtask record_kicad_ipc_replies -- --ignored
```

Then run `cargo xtask api-compare` again and read the `KiCad goldens:` line.

## Mutations to run

Make one change, see the failure, restore the line.

| Change | Must fail |
| --- | --- |
| reverse the list in `GetNets` (after recording) | `api-compare`: `KiCad golden GetNets` |
| `crates/api/src/pcb/query_netclass.rs` `net_class_json`: drop `clearance` from `params` | `api-compare`: the `net_settings` pairs |
| `crates/api/src/pcb/info.rs` `handle_save_document`: return `Ok(())` without `engine.save()` | `api-compare`: `SaveDocument (the board file holds the change)` |
| `crates/api/python/pcbnew/_geometry.py` `KiROUND`: banker's rounding | `pcbnew-helpers`: the `KiROUND` count rises |
