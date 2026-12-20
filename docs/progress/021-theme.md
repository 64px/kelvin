# 021-theme

Goal: `cargo xtask theme-check` reports 0 problems on branch `021-theme` (from main 8aee352b7). Evidence: ~/kelvin-build/021/theme/.

## Fixes

1. `shell/attach/show.rs` raw colours: the six agent mark colours and the halo moved to `theme/marks.rs` (`agent_mark`, `agent_mark_halo`), same values.
2. `shell/tools/smart_guides/slants.rs` `Slant::Axis` label: `field_angle` of the angle rounded to 0.1, same visible text as before ("A–B · 45°", "A–B · 30.5°").
3. `shell/chrome.rs` `menu_chevron` open state: `.hover(TRANSPARENT).press(c.pressed)`.
4. Off the grid: `.px(6.0)` -> `step::S1H` (show.rs), `.gap(6.0)` -> `step::S1H`, `.px(2.0)` -> `step::HALF` (rotate_card.rs). Same pixel values. (The "budget as it stands now" table in the report is the list of current counts, not grid_budget.txt; the file has no lines for these two files.)
5. Frame-thread touches, decision per place. Budget lines added to `theme/frame_touch_budget.txt` (the file has no reason column, reasons are here):

| Place | Decision |
| --- | --- |
| configure_paths/mod.rs settings 1 | one-shot: opening or confirming Configure Paths loads kicad_common.json; KiCad does it synchronously. Budgeted. |
| kelvin_json.rs file 5->6 | `try_read` (added with the updater lane) reads the small kelvin.json like `read`; called on Preferences open and updater checks, never per frame. Budgeted. |
| preferences/mod.rs settings 1->2 | `save_viewer3d_options` on Preferences OK; one-shot user action, KiCad saves synchronously. Budgeted. |
| shell/attach/show_scenes.rs wait 1 | `recv` in the `--scene` driver (`agent-show-*` scenes) only; no interactive frame loop. Budgeted. |
| shell/attach/wire.rs wait 2->5 | 3 new `Mutex::lock` on `turned_away` (BTreeSet<u64>, microseconds, never held across I/O). `Waiting` locks run on the accept/session threads. Budgeted. |
| shell/keymap/manual.rs file 2 | a `#[test]` in `keymap/tests.rs` (cfg(test)); the scan does not see the module's cfg. Budgeted. |
| shell/menu_reach_tests/board_only.rs file 3, schematic_only.rs file 1 | test modules (`#[cfg(test)] mod menu_reach_tests`). Budgeted. |
| shell/palette/report/gh.rs process 1 | `run` is only called by `gh::account` and `gh::create_issue` from the `kelvin-report-login` / filing worker threads. Off the frame thread. Budgeted. |
| shell/scene_table/stage.rs whole design 1 | `engine_apply` in scene `point-editor-zone` setup, headless `--scene` runs only. Budgeted. |
| shell/settings_load.rs settings 1 | `migrate_once` runs once at startup (`load_app_settings`) and only until both markers are written. Budgeted. |
| shell/tour/entry.rs wait 1 | `recv` only when `loads_wait` (headless scene runs, same as `shell/mod.rs` line 1321); the live app uses `try_recv`. Budgeted. |
| shell/tour/facts.rs whole design 2 | `Edge::link` caches the answer per engine revision, so the two `engine.query` calls run once per edit, on the practice board only (3 footprints, 4 tracks, 6 pads in the embedded lamp project). Constant and tiny. Budgeted. |
| shell/tour/lamp.rs file 4 | `extract` runs on the `kelvin-tour-open` thread (`entry.rs` spawn); the scratch folder is removed in `Drop`, reached through `drop_later` (the `kelvin-drop` thread). The only synchronous path is `begin_tour` without a waker (headless scenes and tests; `Entry::At` is set only there). Budgeted. |

Nothing was moved off the frame thread: every place was already off it, headless-only, a test, or a one-shot user action.

## Gate numbers

- `cargo xtask theme-check` on seat-app2 at commit 348f70ac1: `ad_hoc_decimals: 47 now, 47 in the list`, `theme-check: 0 problems` (before: 11 problems; run1.txt, run2.txt in ~/kelvin-build/021/theme/).
- `cargo test -p kelvin-app -- smart_guides attach:: rotate_card theme:: chrome`: 98 passed, 0 failed, 3 ignored (tests.txt).
- `python3 ~/kelvin-build/021-size-check.py`: no file over its limit.

## Snapshots judged (~/kelvin-build/021/theme/)

- `agent-show-part.png`: ring, line and tag borders keep their red, cyan and halo colours (values unchanged, now from `theme::marks`); tag padding unchanged (S1H = 6).
- `craft-guides-45.png`: 45° guide label and pill unchanged. The A-B (Slant::Axis) label has no scene; its text path is `field_angle` of the angle rounded to 0.1, same text as the old trimmed `{:.1}`.
- `rotate-angle.png`: card, field gap and header padding unchanged (tokens equal the old literals).
- Not shown: the `menu_chevron` open press state (static PNG cannot show a press).

Untested path: no scene or input replay for the chevron press state or the A-B label.

## Notes

- Scene contract line `rotate-angle-invalid shows "Rotate U1"` fails (`cargo xtask scenes --only rotate-angle`: "FAIL rotate-angle-invalid"). Not caused by this lane: the invalid card text is "Type a number of degrees" in the code before my change. Left for the orchestrator.
