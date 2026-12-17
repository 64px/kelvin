# One-call approval for a literal setup script

State: written, not compiled, not run. It needs the one-line change below in `crates/ax`.

## Root: apply this

`crates/ax/src/do_tool.rs`, in `run_request` (line 313 when written):

```rust
let declared = matches!(action, Some(Action::Setup | Action::Code(_))).then(|| reply.as_object_mut()?.remove("declared_rules")).flatten();
```

Only `Action::Setup` is there now. `declared_rules` stays host authority: the script's return value is nested under `result` in the execute reply, and only `surface/setup.rs` adds the top-level key. It is the engine's own rule delta.

Without this change, an eligible script is still held with `rules_changed`, and its reply shows a stray `declared_rules` field.

## What is eligible

`do {code, save: true}` on a standalone session is treated like `do {setup, save: true}` only when all of these hold:

| Condition | Where |
| --- | --- |
| The whole script is `return kelvin.setup({...})`, with an optional `;` | `literal_patch` |
| The object is not empty and holds only literals: objects, arrays, quoted strings, JSON numbers, `true`, `false`, `null` | `literal_patch` |
| `save: true`, no `preview`, no `expected_rules`, no `accept` | `literal_code` |
| `net_classes.replace` is not `true` (same rule as `do {setup}`) | `declarable` |
| The design has no unsaved change when the script starts | the `"execute"` arm in `do_request` |

Refused by the parser: a line break or comment after `return`, identifiers and calls as values (`mm(1)` too), spread, computed or shorthand keys, getters, template strings, `undefined`, `NaN`, `Infinity`, non-JSON numbers and string escapes, `__proto__` keys, duplicate keys, holes, any second statement or trailing expression, and nesting deeper than 16. A refused script keeps today's behaviour: it runs and a rule change waits for review.

The script itself runs unchanged, so its return value (the full pages, not the `do {setup}` brief), errors and rollback are the same as before. Retry keys hash the arguments as sent. The attached app, the old tool list and `do {setup}` behave as before. `do {setup}` still refuses a dirty design; a script on a dirty design still runs and is reviewed.

One difference from `do {setup}` remains: a script applies pages in its source order, and `do {setup}` applies them in sorted key order.

## Files

- `crates/cli/src/surface/setup.rs` (new): parser, eligibility, the delta capture that `apply_setup` now shares, tests.
- `crates/cli/src/surface.rs`: `mod setup;`, `apply_setup` calls `setup::execute`, `do_request` passes a `Standalone` state to `do_tool::run` (its `Inner` is a `fn` pointer, so it cannot capture). Another agent was editing this file at the same time (attached-mode observation); those edits are untouched.

## Tests and mutations

Run `surface::setup::tests` in `kelvin-cli`. Six tests. After they pass, make each change below, confirm the named test fails, and restore.

| Change | Test that must fail |
| --- | --- |
| Revert the `do_tool.rs` line | `a_literal_setup_script_saves_the_same_files_as_the_setup_argument` |
| Drop `&& !session.has_unsaved()` in `do_request` | `other_scripts_and_dirty_designs_still_hold_rule_changes_for_review` (dirty) |
| Make `declarable` return `true` | same test (replace), and `previews_explicit_approvals_and_class_replacement_are_not_declared_setup` |
| Drop `source.rest.is_empty() &&` | `anything_but_one_literal_setup_call_is_not_read_as_one` |
| Add `'\n'` to the characters trimmed after `return` | same test |
| Drop `key == "__proto__" \|\|` | same test |

Then run `cargo xtask comments`, `file-size`, `dup-fn` and `swallow`.

## Installed Mac CLI

`/Applications/Kelvin.app` 0.2.0 was run over stdio MCP, offline, with its own `HOME` in a scratch folder, no GUI. It has neither `kelvin.setup` nor `do.setup`, so it cannot give a before or after for this change. It did confirm one parser rule: `return`, a line break, then `kelvin.setup(...)` returns `null` without calling anything, while the one-line form reaches the call (and fails there as `not a function`).
