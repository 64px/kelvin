# 022-patch-and-lock

Branch `022-patch-and-lock`, from `main` at 620a30841. Plan: `docs/plans/2026-12-20-0.2.2.md` section 3.

## Scope

1. `kelvin.patch(edits)`: one polymorphic bulk setter, compiled into one `kelvin.apply` batch (one transaction, one undo step), mm by default.
2. `do {if_revision}` and a default recent-human-edit guard for attached sessions that apply at once (Trusted): a write that rests on a revision the agent last saw is refused when the design moved since (a human edit) or while the user drags; the refusal names what the user changed.

## Decisions

- `kelvin.patch` lives in a lazily loaded module `crates/plugins/src/patch.js` (like `setup.js`), with a stub in `prelude.js`: the prelude stays small and the module costs nothing in runs that never call it.
- Targets: `ref` (name, glob, list, pad `U1.3`) or `id` (one or a list). A ref names the symbol and the footprint that carry it, so `value` lands on both. Keys: `value`, `fields`, `pos` [x, y] mm, `angle`, `layer`, `net`, `width`, `locked`. `value` is `fields.Value`. A key applies to every resolved kind that takes it and is a problem only when none does. Every problem is collected before anything runs; the error names all of them and says nothing was changed.
- The guard sits in the app (`attach/stale.rs`) because only the app sees a drag and reads the human edits in the same step as the write.
- Seen revision: the app stores, per session, the revision at the agent's last design-showing call (non-JSON `summary` which is `open`, `render`, any query) or last passed guarded write. The internal JSON `summary`, `check`, `save` and `observe` calls that `do` makes do not count. A guarded write is refused when an edit-log note after that revision is not the agent's own.
- The default guard covers Trusted (`TrustedLive`) only, as the plan says. Auto-apply (`ApplyThenReview`) and Review are not guarded by default: an existing test (`an_undo_run_takes_back_every_step_and_stops_at_a_persons_change`) pins that an Auto-apply step lands after a person's edit and the run undo stops there. An explicit `if_revision` is enforced in every mode.
- A read-only `do` script is refused while stale too: a script cannot be told apart from a writing one before it runs. The refusal says to `open {}` and repeat.
- Guarded wire tools: `execute`, `plugin` (run), `edit`, `apply_batch`, and every command tool. Not `undo` (an agent already takes back only its own steps), not `save`.
- Edit log: the engine keeps the last 64 edits (revision, author, label, up to 8 items) so the refusal can name what the user changed. More than 64 edits since the agent's read reads as moved with `changed_unknown`. Undo and redo by the UI count as the user; an agent's own undo is credited to the agent.
- Local (file mode) `if_revision` is compared with the `summary` revision by the `do` tool itself; attached mode forwards it on the wire for `execute`, `plugin`, `edit` and `apply_batch`, and the app enforces it.

## Done

- Engine edit log (`core/edit_log.rs`) and `ax::changes_since`; `open_error.rs` split out of `core/mod.rs` to stay under the line limit.
- `kelvin.patch`: `plugins/src/patch.js`, prelude stub, `kelvin.d.ts`, search vocabulary (`script.tsv`, `SYNONYMS`), `SCRIPT_WRITES`; 7 tests in `plugins/src/tests_patch.rs`.
- `if_revision` in `do`: parse, local check (`do_tool/revision.rs`), forwarding for `execute`, `plugin`, `edit` and `apply_batch` (`session/remote.rs`), enforcement in the app.
- App guard (`attach/stale.rs`): stale-revision and user-is-dragging refusals in Trusted mode; 5 tests in `attach/stale_tests.rs`.
- Agent text: `do` names `if_revision`; the instructions show `kelvin.patch` in place of the single-move example. Pin and `docs/ax/text-changes.md` updated. `docs/ax/mcp.md` documents the guard.
- Proof bar: `thirteen_resistor_values_change_in_one_do_call_with_no_search` (real `kelvin mcp`, one `do`, no `search`, `PATCHED 26`).

## Gates (seat-ax, debug, 2026-12-20)

`cargo check --workspace --all-targets` ok; `comments`, `dead-pub`, `dup-fn`, `swallow`, `test-bar`, `file-size` 0; `agent-text` ok (tools/list 3,435 B, instructions 1,236 B); `021-size-check.py` 0 over. Tests: engine `ax::` 188 passed, `undo` 98, `draft` 20; plugins 447; ax 294 + 3; cli bin 142, `--test mcp` 14; app `shell::attach` 70.

## Merge of main (6c8ccb461, agent-context), 2026-12-20

Conflicts in `engine/src/ax/mod.rs` (both exports kept), `text-changes.md` (both entries kept) and the pin (regenerated: tools/list 3,448 B, instructions 1,236 B, always-on 4,684 B). The wait wording of the `do` description lost five bytes ("default: limit, clamped 45–300"), because the two lanes together were 3 B over the tools/list ceiling. Main had split `OpenError` out of `core/mod.rs` as `file_errors.rs`, the same fix as my `open_error.rs`; mine is dropped. `do_tool.rs` came to 1,002 lines; the guard call moved into `do_tool/revision.rs` (1,000). Two stale allow-list entries on main (`keymap.rs`, `tools/mod.rs`) were lowered to their present length. Gates and tests on seat-ax: `ax::` 190, plugins 452, ax 296 + 3, cli bin 142, `--test mcp` 14, `shell::attach` 70, `shell::agentbar` 25.

## Break-checks

`~/kelvin-build/022/patch-and-lock/break-checks.md`: every kept test fails when its one line is changed. A test and its code (`forget_after` in `take_back`) were deleted because no test could fail: `apply_with` refuses while a draft is open.

## Not proven

- Auto-apply and Review are not guarded by default; only an explicit `if_revision` guards them.
- No real mouse drag: the drag is a move gesture started through `tools::edit::start`.
- `changed_unknown` (more than 64 edits since the read) is tested in the engine, not through the app.
- `kelvin.patch` on a schematic-only or board-only project, and on a reference that two sheets share, is untested.
- Two sessions that attach under the same agent name count each other's edits as their own.
- Timings are the debug build on a busy seat.

## Evidence

`~/kelvin-build/022/patch-and-lock/` (`proof-bar.md`, `break-checks.md`, raw outputs).
