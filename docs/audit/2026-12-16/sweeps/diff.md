# Held save with no `rule_diff` or `rule_id`

Status: fixed in source, not built or tested. The parent runs both.

## Symptom

Design case transcript, tools 51 to 69. Every save was held as `rules_changed` with six reasons, and no reply carried `rule_diff`, `rule_source` or `rule_id`. Tool 56 sent an earlier id and got `rule_mismatch`, again with no diff to review. Tool 69 saved with `accept: ["rules"]`.

## Cause

`crates/engine/src/core/rule_state.rs`, `Diff::described`. A setting missing on one side and `null` on the other counts as a change, but both printed as `null`. The row then had equal values, and the `Option` collect dropped the whole diff, including every real row. `crates/ax` offers no `rule_id` without a diff.

## Reproduction

Offline, on a copy of the 23:25 debug binary with isolated settings. Project file `{}`, small board, one call:

```
do {path:"t.kicad_pro", save:true, code:"kelvin.apply('netclass.assign',{netclass:'Default',patterns:['+5V']}); return 1"}
```

Reply: `no: rules_changed`, no `rule_diff`, no `rule_id`. `netclass.assign` writes `net_settings.netclass_assignments: null` into a project that lacked the key.

The transcript does not include the project file, so the key that triggered it in that run is unconfirmed. The fix covers any key.

## Fix

The missing side of such a row now reads `"(absent)"`, and `described` returns every row. What counts as a rule change is the same, the save is still held, and `board_only` is treated as before. Test: `a_setting_absent_on_one_side_and_null_on_the_other_keeps_the_rule_diff_approvable`.

One effect to check: `setup_delta` uses the same function, so an exact setup that hit this case can now match its declared rows. It still needs the full diff to equal the declared one.

## DRC, ERC and size

Not the cause here. The reply had no "design changed while it was checked" hold, so the two reports did not disagree. `do_tool.rs` computes `rule_id` from the whole diff, with no size cut that I found. A very large diff was not tried. No change needed outside the engine.
