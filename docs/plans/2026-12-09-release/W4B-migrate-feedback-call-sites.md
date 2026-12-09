# W4B Move every toast call site onto the feedback table

| | |
| --- | --- |
| Track | The window |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group W (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. It is large, mechanical, and each decision comes from a table that W4A wrote. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group W (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (checks 40 of the migrated sites against the table, and every scene picture) |
| Size | L, about 1,500 changed lines (480 sites, most one line each; no new logic) |
| Depends on | W4A |
| Blocks | none |
| Owns | every file under `crates/app/src/` that still calls `.toast(`, `.toast_with_action(` or `push_toast(` after W4A (list: `docs/feedback-allow.txt`), `crates/app/src/shell/scene_table.rs` and the scene files that stage a toast |
| Shares | `footprint_editor/mod.rs`, `symbol_editor/mod.rs`, `shell/plugin_runner.rs` with any lane that edits them (smallest edits, line by line) |

## Outcome

- `docs/feedback-allow.txt` is empty and deleted. `cargo xtask feedback` passes with no allowlist: the only place that makes a toast is `shell/feedback.rs`.
- Each former toast now names its kind. Most become nothing (the canvas answered), a status flash (a mode), an inline mark, or a dialog report. The ones that stay toasts say something the screen cannot.
- The staged scenes show no stale toast (UI-b4-07), and no scene shows two announcements of one event.

## Findings covered

| Id | Sev | One line | Where |
| --- | --- | --- | --- |
| UI-b4-07 (staging half) | S1 | Scenes that stage a toast over a screen that does not need it | `shell/scene_table.rs`, `shell/scenes/*.rs` that call `toast` |
| UI-b5-06 (wording half) | S2 | "Layer 21 cleared" uses an internal number | `gerbview/` (the toast; say "Layer \"F.Cu\" cleared" using the layer's name) |

All other W4 findings are covered by W4A; this package is the migration W4A names.

## How the code works today

- 482 call sites of `.toast(` and `.toast_with_action(` outside tests. Top files: `footprint_editor/mod.rs` 22, `symbol_editor/mod.rs` 17, `shell/plugin_runner.rs` 16, `shell/mod.rs` 15 (W4A migrates these), `layers_panel/colors.rs` 10, `workspace/circuit.rs` 9, `saving.rs` 9, `drawing_sheet_editor` 9. Count them fresh with `rg -c '\.toast(|\.toast_with_action(|push_toast\(' crates/app/src` before starting; the numbers move while the tree is gardened.
- After W4A: `State::say(Kind, title, detail)`, `say_refusal`, `say_applied`, the table in `shell/feedback.rs`, the allowlist in `docs/feedback-allow.txt` with a count per file.

## Work in order

1. Take the files of the allowlist in the order of count, largest first; one commit per file or per directory.
2. For each call site, choose the kind by the table in W4A (copy it into your working notes; do not reinvent kinds):
   - The message confirms something the picture already shows (a part moved, a layer toggled, a colour set, a field applied): delete the call. If the call carried an Undo, the rail's last-action slot already carries it; delete.
   - The message reports a mode change (grid, snap, units, active layer): `Kind::Mode`; the rail field flashes.
   - It reports a refusal ("Not done: ..."): `Kind::Refusal { near }` with `near` set when the code knows the item or field.
   - It reports a long job start: `Kind::Progress`, which sends nothing now; the rail's job item exists.
   - It reports a result that no screen shows (counts of a bulk change, an export path, a library written): `Kind::HiddenEdit` or `Kind::Info`, with `detail` in the user's words (no ids, no internal numbers, no `Debug` output).
   - Save and load failures: `SaveFailed`/`LoadFailed`.
   - Plugin messages (`shell/plugin_runner.rs`): `Kind::Info` when the plugin asked for a notice, `Kind::Refusal` for permission denials. The plugin API's `notify` keeps its contract; only the surface is routed.
3. When one function has two announcements of one event (a toast plus an `s.status` text or a rail text, or a toast plus an inline label), keep the one the table names and delete the other.
4. Scenes: for every scene in `scene_table.rs` whose setup calls a toast function, remove the call unless the scene is named for toasts (`toast-*`). Re-render and check.
5. Lower the counts in `docs/feedback-allow.txt` after each file (`cargo xtask feedback --record`), and when the file is empty delete it and the `--record` path.
6. Windows and Linux: nothing platform specific.

## Proof

- `cargo xtask feedback` clean with no allowlist (run it; paste the summary line). Break once: add a `.toast(` call to a file and see it fail.
- `cargo check --workspace --all-targets` and the app tests that touch the changed files (`cargo test -p kelvin-app` with the lane's target dir).
- The 26 scenes of W4A's picture list plus every scene whose staging changed, rendered before and after; the reviewer opens each pair. A migrated site that became silent must not leave the user without feedback: for each deleted toast, the report names the on-screen answer (one line per file).
- Sample audit: the reviewer takes 40 random migrated sites and checks the kind against the table.
- No new test per site (AGENTS.md rule for tests). Existing tests that asserted a toast title are rewritten to assert the table's surface or deleted when they restated the code.

## Out of scope

- Rewording titles beyond the internal-number and debug-text cases (the copy track). Changing the plugin API. New kinds (go back to W4A's table; ask the orchestrator).

## Owner decisions

None.

## Dropped

None.
