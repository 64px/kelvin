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

- Engine edit log (`core/edit_log.rs`), `ax::changes_since`; `open_error.rs` split out of `core/mod.rs` to stay under the line limit.
- `kelvin.patch` (`plugins/src/patch.js`, d.ts, `SCRIPT_WRITES`), 6 tests in `plugins/src/tests_patch.rs`.
- `if_revision` in `do` (parse, local check, wire forwarding), app guard with the drag refusal.
- Agent text: `do` description names `if_revision`; the instructions show `kelvin.patch` in place of the single-move example.

## Remaining

Run the whole set of module test filters, the gates, break-checks, the `agent-text` pin, and the proof-bar numbers.

## Evidence

`~/kelvin-build/022/patch-and-lock/`
