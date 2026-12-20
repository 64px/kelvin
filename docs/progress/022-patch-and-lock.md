# 022-patch-and-lock

Branch `022-patch-and-lock`, from `main` at 620a30841. Plan: `docs/plans/2026-12-20-0.2.2.md` section 3.

## Scope

1. `kelvin.patch(edits)`: one polymorphic bulk setter, compiled into one `kelvin.apply` batch (one transaction, one undo step), mm by default.
2. `do {if_revision}` and a default recent-human-edit guard for attached sessions that apply at once (Trusted and Auto-apply): a write that rests on a revision the agent last saw is refused when the design moved since (a human edit) or while the user drags; the refusal names what the user changed.

## Decisions

- `kelvin.patch` lives in a lazily loaded module `crates/plugins/src/patch.js` (like `setup.js`), with a 6-line stub in `prelude.js`: the prelude stays small and the module costs nothing in runs that never call it.
- The guard sits in the app (`attach/stale.rs`) because only the app can see a drag and read the human edits atomically with the write. The MCP side only reports what the agent last saw (`seen_revision`, from `Keys`) and the explicit `if_revision`.
- Guarded wire tools: `execute`, `plugin` (run), `edit`, `apply_batch`. Not `undo` (an agent already takes back only its own steps), not `save`.

## Done

(see below as the lane advances)

## Remaining

Everything: implementation, tests, text budget, proof.

## Evidence

`~/kelvin-build/022/patch-and-lock/`
