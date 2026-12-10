# ol-o2a-rest (O2a rest, group O-L)

Branch: t3/ol-o2a-rest. Package: docs/plans/2026-12-09-release/O2a-the-first-screen.md (ruling section).

Done:
- Step 9 move: start_wizard/agents.rs, marks.rs, view_agents.rs git-moved to crates/app/src/connect_agents/; kit.rs holds the moved view helpers (button, panel, section, note, tick, Weight). Standalone modal (scrim, head, scrolling body, Cancel/Connect footer) opened by palette command "Connect an agent outside Kelvin"; State field connect_agents replaces start_wizard; modal_open updated; leaving.rs wizard-cancel line removed; support.rs now keys on first_run.
- Rest of start_wizard deleted (mod, views, open_with, pictures, scenes, tests). Agent tests moved to connect_agents/tests.rs, adapted to the modal (tick, connect-only-writes, replace-after-failure).
- Step 5 states in first_run: mod keeps the whole Scan (found, too_new, unreadable) plus installed_kicad() result; Blocked = NoKicad (installed lead variant), Unreadable (mono path + OS error), TooNew. Gate replaces the old Ai-first start when nothing readable was found. Browsing to a folder clears the gate and returns to step 1.
- Step 3 no-board: lead already "Kelvin found no recent board."; demo boards (welcome::demo_project pic_programmer/stickhub) now fill empty board lists (step 3 fallback and gate demo cards, hidden when demo_project returns None). Gate demo rows open the demo after finishing the gate.
- Again mode: new_forced(again=true); heading/lead per spec (bring_over keeps replaced files under carry-over-undo and the ledger records them, so the lead is true); all parts on by default; primary "Bring it over" on the boards step, no board opened afterwards (toast "Brought over from KiCad X"); Cancel instead of Start fresh; Esc on the first step cancels and writes nothing; close_first_run only toasts/refits after an Opening phase, so Cancel with a board open shows no false "opened".
- Palette actions (append-only rows, no keys): BringKicadSettingsAgain, ShowFirstRun, ConnectAgentOutside; dispatch in shell/mod.rs. KiCad import (Report) and Remove what was brought over not built: waits for O2b ledger work.
- Scenes: first-run-2-no-agent-found, first-run-2-replaces-entry, first-run-3-no-board, first-run-opened, first-run-opened-no-ai, first-run-none, first-run-none-installed (fake installed path, no machine read), first-run-unreadable, first-run-too-new, first-run-again registered; design-none and grade-skip-onboarding rows added per scene; start-wizard* and intro rows removed from scene-contract.tsv, scene_table.rs and scene-identical.txt (intro film code kept in intro.rs).
- Engine dead items deleted: SourceContents/source_contents, LibrariesMode::CreateBlank, stock_tables_missing, with their tests. finish_privacy kept (allowlisted unwired port, not affected by this package).

Remaining:
- PC seat check/test/build/xtask gates (seats busy with int-* batches at last poll).
- Mutation seen-failing for the two new first_run tests.
- Render new scenes once and judge; write done/O2a.md; commit.
