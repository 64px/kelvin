# A7b A run as a unit: the change list, checkpoints, undo of all, and a record in the project

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Sonnet 5.5**: the lead of group A-3 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: it adds a notion (a run) to the engine's history and to the saved record, and it touches the undo contract |
| Reviewer | the orchestrator. Before the ruling: orchestrator |
| Size | L, about 1,100 changed lines (about 550 code, 550 tests and fixtures) |
| Depends on | A2a (the `do` structure, `saved`), A3f (`left_undone`), A3d (`render` with marks, PNG save) |
| Blocks | A7d (the run card in the app uses the same run), A9d (the `change` family grades the change list) |
| Owns | `crates/engine/src/core/mod.rs` (a run id on `Entry` and `Transaction`, `Engine::run_changes`, `Engine::undo_to`), `crates/engine/src/vcs/diff/source.rs` (one `Side::from_text` constructor), `crates/engine/src/ax/changes.rs` (new), `crates/ax/src/do_tool.rs` (the arguments `checkpoint` and `undo` values), `crates/plugins/src/prelude.js` and `kelvin.d.ts` (`kelvin.changes`, `kelvin.checkpoint`), `crates/ax/src/ax/picture.rs` (`render {changes}`), `crates/engine/src/vcs/local_history.rs` call on save |
| Shares | `core/mod.rs` with every engine package (one field and four methods here); `do_tool.rs` with A2a, A4b, A5 (order A2a, A4b, this, A5) |

## Outcome

- `kelvin.changes()` (and `do {code}` replies with `changes: n`) answers: what is different from what is on disk, or from a named checkpoint: per document, items added, removed and modified with their names, the nets and rules that changed, in at most 2.5 KB, with a count of what was cut.
- `render {changes: true}` returns the before and after picture of the changed region (the diff strip that `kelvin ax diff` draws, `ax/diff.rs`), so an agent that changed 20 things checks them in one call; the app uses the same picture in its run card (A7d).
- `kelvin.checkpoint("name")` names the point; `do {undo: "all"}` and `do {undo: "to:name"}` take back a whole run or everything since a checkpoint, in one call and one undo step each way. `redo` makes it again.
- A save by an agent writes the author into the project's local history as the snapshot title ("Agent <name>: <run label>", with the run's step count), so History in the app, `git log` of the local-history repository and `kelvin ax diff` name who made each version. The saved KiCad files stay exactly KiCad's bytes (no attribution inside them; the user's files are not changed by this package).
- An agent's undo takes back only the agent's own entries (the rule of `ax/edit.rs:618` stays); `undo "all"` stops at the first entry by a person and says so.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-08 | S2 | attribution is session memory; a saved file does not say that an agent wrote the change | `crates/engine/src/core/mod.rs:538` `Author`; `crates/engine/src/vcs/local_history.rs:236` `commit_snapshot` (callers are `project/first_save.rs` and tests; not the MCP save path: not verified) |
| AG-09 | S2 | no cumulative change list, no before and after picture, no checkpoint; undo is one step per call | `crates/engine/src/ax/edit.rs:607` `undo`; `crates/ax/src/ax/diff.rs`; `crates/engine/src/vcs/diff/source.rs:121` `Pair` |

## How the code works today

- History is a stack of entries with a label and an `Author` (`mod.rs:538`: `Human` or `Agent {name}`); `history_entries()` (`:876`), `history_top` (`:880`), `undo_depth` (`:872`), `merge_undo_since(depth, label)` (`:890`) which folds the entries above `depth` into one, refuses when any is by a person, and keeps the first entry's author. It is used only by the plugin runner (`app/src/shell/plugin_runner.rs:431`). The history does not keep the diff of an entry.
- A diff between two states exists as a pair of files: `Pair {kind, before: Side, after: Side}` (`vcs/diff/source.rs:121`), `Pair::diff()` for the item list, and the strip picture of `kelvin ax diff` (`ax/diff.rs`, `DiffPicture`). A `Side` can hold bytes in memory (`contents`, `source.rs:70`) and be read as a board or a schematic (`board()`, `schematic()`).
- The engine can render any open document to KiCad text: `Design::render(doc)` (`core/design/libraries.rs:128`), and knows which documents changed: `Engine::modified()` (`mod.rs:908`).
- The attached app already shows each call's ghost diff (`attach.rs:578`) and the author in History (`history.rs:44,134`).

## Work, in order

1. **The run.** Add `run: Option<u64>` to the history entry and to `Transaction` (`mod.rs:544`). The MCP session and the attached session set the run id when the session starts (one run per `kelvin mcp` process, per agent name and attach session). `Engine::run_entries(run)` returns the entries of that run. `merge_undo_since`'s check ("any entry by a person") is the rule for `undo_run`: add `Engine::undo_run(run, to: Option<&str>)` that folds the run's entries above the checkpoint into one entry, labelled "Agent run (n steps)", then undoes it; stop at the first human entry above it and return `stopped_at`. Trap: an entry by a person in the middle of a run makes "undo all" unsafe; the rule is to stop at it, not to skip it.
2. **The change list.** `changes::since(engine, baseline)` where baseline is `Disk` (default) or a checkpoint. For `Disk`: for each document in `engine.modified()`, build `Pair {before: Side::on_disk(file), after: Side::from_text(shown, design.render(doc))}`; `Pair::diff()` gives the item diff; summarise with the same naming as `ax/edit.rs` `edited` (`:624`: items by reference and net, not by uuid) into `{documents: [{file, added, removed, modified: [{item, what}]}], nets: {...}, more}`. For a checkpoint: store the rendered text of the modified documents at `kelvin.checkpoint(name)` (in the session; not on disk) and use it as `before`. Rendering is one text write per modified document; the executor times it on the largest corpus board and writes the number (over 300 ms: render once per call and cache by revision).
3. **The picture.** `render {changes: true}` builds the same `Pair` and calls the strip drawing of `ax/diff.rs` with `StripOptions` (`DEFAULT_STRIP`, `MOST_CROPS` 40 there; use 6 crops, 1000 px). The strip is returned as the picture, no file left behind (the stray-file lesson of AG0 4b). Add `changes` to the `render_schema`.
4. **The checkpoint and undo values.** `do {checkpoint: "name"}` and `kelvin.checkpoint(name)` (a checkpoint of the same name is replaced); `do {undo: "all"}` and `{undo: "to:name"}` next to the existing `"undo"` and `"redo"` words (`do_tool.rs:77` `TAKES` lists `undo`; `:114` text). The reply says what was taken back: the change list that undo removed, in the form of step 2.
5. **The record.** On `save` by an agent session, call `LocalHistory::commit_snapshot(files, title)` (`local_history.rs:236`) with the title above. First find out whether the MCP save path already calls it (`rg commit_snapshot` finds callers only in `first_save.rs` and tests, so likely not). If the project's local history is switched off (`config.enabled`), do nothing and say so in the reply. The title is written once per save; a session with no change writes none. This does not touch the files' bytes.
6. **Surfaces.** `kelvin.d.ts`: `changes(since?: "disk" | string)`, `checkpoint(name)`. One row in `recipes.tsv` ("what did I change", "undo everything", "compare before and after"). The reply of every changing `do` ends with `changes: n documents, m items` so that the agent knows without asking (A3f's `left_undone` convention for what is left).

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-09 | task 8 (compare before and after) used 16 shell calls in `v02` (AG0 4b tally 2) | one `kelvin.changes()` and one `render {changes}`; `undo "all"` is one call |
| AG-08 | the snapshot list of a saved project does not say who | the title names the agent and the run |

- `changes_equal_the_diff_of_the_files_on_disk_after_a_save` (checks logic against an independent expectation: the diff of the file before and the file after a save, computed with `kelvin ax diff`'s own path): the change list of an edited corpus board equals the list from comparing disk to disk after saving. Break: skip removed items.
- `undo_all_stops_at_a_persons_change` (pins the safety rule of step 1 and the existing `edit.rs:618`): agent change, person change, agent change; `undo all` takes back the last one and says `stopped_at`. Break: skip the check; the person's change is lost.
- `a_checkpoint_returns_the_board_it_named_and_redo_returns_the_run` (guards the contract): bytes of the rendered board at the checkpoint equal the board after `undo to:name`. Break: drop one entry from the fold.
- `an_agent_save_titles_the_local_history_and_writes_the_kicad_bytes_unchanged` (guards the user's files: no byte differs from a save without the title). Break: pass the title into the writer.
- Picture: the executor opens one strip for a 20-item change and judges it by eye.

Gates: `cargo xtask roundtrip` unchanged (no writer change).

## Out of scope

Attribution inside the KiCad files (no: the format is KiCad's). A scratch Git branch (D2). Merge of a person's edits with an agent's (D3). The run card in the app (A7d).

## Owner decisions

D2 (no scratch Git branch; default none). The local-history title is mine; the owner can change the wording.

## Dropped

Per-item blame ("who moved C5"): the history keeps entries, not items, and the title per save is enough for a person to find a version. Not verified: that `Side::from_text` needs only the `contents` field (the executor reads `source.rs:70-110` for the git path that already sets it).
