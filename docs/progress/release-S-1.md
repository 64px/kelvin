# Release 0.2.0, group S-1: files on disk and crashes

Lead: thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Aef65f59f-468d-4410-a384-145077d11fed` (Sonnet 5.5, MacBook). Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Integration branch `int/S-1`, worktree `~/Honey/kelvin-wt/int-S-1`, seat `seat-eng`.

| Package | Builder | State | Branch | Thread | Batch |
| --- | --- | --- | --- | --- | --- |
| S1a | lead | merged into v02 (b01c469d1) | int/S-1 | this thread | 1 |
| S1d | Ember | merged into v02 (b01c469d1) | t3/S1d | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1d-start | 1 |
| S1b | Ember | merged into v02 (7f480f8a8); zip deviation approved | t3/S1b | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1b-start | 2 |
| S1c | Ember | merged into v02 (874e8dec0) | t3/S1c | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1c-start | 3 |
| S2a | Ember | merged into v02 (874e8dec0) | t3/S2a | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s2a-start | 3 |
| S1e | Ember | merged into v02 (874e8dec0) | t3/S1e | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s1e-start | 3 |
| S2b | Ember | merged into v02 (874e8dec0) | t3/S2b | thread:delegated-task:command%3Amcp%3Aab86a3ad-c1cb-45e7-9849-df1fac04ec04%3Adelegate-task%3As1-s2b-start | 3 |

## Decisions

- S1a: the lock holder takes a shared OS lock and a probe asks for it exclusively (an exclusive holder would stop KiCad and Kelvin from reading the owner on Windows). The CLI and `kelvin mcp` never take over another user's or host's lock. `kelvin pcb update|stitch --dry-run` and a table-only `pcb stackup` claim nothing. `open` of the open design reloads when its files changed on disk.
- S1a: `live_holder` of the package is not added (no caller); `held_by_other_process` covers it.
- S1a touched outside its list: `core/engine_apply.rs` (renote after file ops), `shell/workspace/shared.rs` ("Keep this copy" now accepts the other tab's change), three old tests that saved over an outside change.
- S1c, S2a, S1e, S2b were batch-built (no lane compiled). The lead compiled, fixed and proved them in batch 3.
- S1e: a failed settings write of Preferences or Configure Paths shows in the dialog footer, not in a toast: toasts draw below dialogs.
- S2a: v02's `engine_send_checked` gets `Err` when the engine panics or is lost.

- Batch 4 (theme-check follow-up): `kelvin_json::update` never waits for its lock; its small read and write stay on the frame thread.

## Open

- v02 fails `the_agent_tool_list_is_ten_tools_within_6000_bytes` (tools/list 5859 B + instructions 1050 B).
- v02 `cargo xtask file-size`: `shell/palette/menu.rs` 1539 lines, 1523 listed (not this group's).
- v02 `cargo xtask project-roundtrip`: `qa/data/pcbnew/keepout_disallow/keepout_disallow.kicad_pro` differs at line 86 (a save adds the default `keepout_disallow`, from v02 `69ce4dbd8`).
- Toasts raised while a dialog is open are hidden behind it (older flows too, for example "Python interpreter not changed").
- `cargo xtask theme-check` still fails on four files that S-1 does not touch: `shell/scene_table/stage.rs`, `shell/sch_highlight.rs`, `shell/tools/route/scenes.rs`, `shell/tools/sheet_draw/scenes.rs`.
