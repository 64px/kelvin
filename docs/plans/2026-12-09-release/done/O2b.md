# O2b The first minute on a real board
Lane: [Kelvin O2b · first minute on a real board](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A0e73d68d-ce03-4fee-aca2-2b03f6a1c464%3Adelegate-task%3A8d51f2f7-4f6a-419a-8eb4-c291f21f750c)   Model: Astra 6.3 High   Branch: t3/o2b-the-first-minute   Commits: 5f9924a3f..28e9e8b89
Files changed: 26 implementation files. Largest by lines changed are ledger.rs (228), receipt.rs (220), first_run/mod.rs (111), project_manager/welcome.rs (90), xtask/src/package.rs (58).
Steps done: 1–9 implemented. Steps not done: batch proofs for 2–8 belong to O-L under EXECUTION §4.
Anchors that moved: O2a uses again and report fields. First launch already called start_intro. The toast queue displays one at a time. Checks finish in shell/checks/run.rs. README only mentions ax setup.
Ran: nothing, batch-built. Static checks only. All 21 changed Rust files parsed with rustfmt --emit stdout. git diff --cached --check passed.
Tests added, seen failing: no, pending the O-L mutations below.
- keeps_the_first_value_of_a_first_time_event_and_adds_to_counters pins first values, elapsed time, counts and path privacy. Allow a second FirstBoard to overwrite the first.
- a_broken_kelvin_json_does_not_stop_the_start pins recovery and preservation. Replace the tolerant field decode with unwrap.
- the_version_to_major_table_matches_the_kicad_header_boundaries pins board versions. Move the first 9 date forward a day.
- the_support_card_waits_for_a_first_board pins five launches after a board. Remove the first_board guard.
- Recovered board_size_uses_the_users_length_unit pins 12.7 mm as 0.50 in. Replace 25.4e6 with 1e6.
- Extended the existing engine ZIP and incremental tests to find the saved copy. Return None from existing_copy.
Scenes rendered and judged: none by lane. Decoded the supplied film’s last frame. Its copper wordmark on pale grey fits the light porcelain ground. Confirm in the batch.
O-L batch proof, from the integration seat with KELVIN_OFFLINE=1 and KELVIN_REF set:
- `blaze build --bin kelvin-app --bin kelvin --bin xtask`, then `blaze test -p kelvin-app -- ledger::tests receipt::tests support::tests board_size_uses_the_users_length_unit first_run first_picture feedback::tests` and `blaze test -p kelvin-engine -- project::first_save::tests`.
- For each scene run `"$target/kelvin-app" --scene "$scene" --size 1440x900 --scale 1 --at 1 --snap "$out/$scene.png"` with no design first. Judge against design-bar §8.
- welcome, welcome-first-run, welcome-first-run-bare, welcome-dark must have four distinct MD5s. Repeat with a private PIC project argument and at 960x640. Expect three recents, two demos, the empty line and dark recents respectively.
- first-run-opened-receipt, first-run-checks-receipt must show 0.38 s with Run checks, then 1.8 s and 12 violations. Check 8 s plus hover, 4 s for other notices, no receipt on later opens.
- open-slow and open-slower must show 3.0 s without Cancel and 12.0 s with Cancel. Cancel a real load, open another board and check the first result cannot replace it.
- open-old-format-notice uses a private ECC83 board (20241229). Save a fresh copy with ZIP enabled and byte-compare both original project and board to ecc83-pp-backups/ecc83-pp-before-kelvin-*.zip. Treat a mismatch as S1 and omit the copy line.
- Check the incremental Save_before-kelvin_1 tag, disabled backups, no repeat after reopen and ordering after receipts. Confirm kelvin.json has only a hash for the project.
- first-run-1, first-run-1-old-format, first-run-none, first-run-3-no-board, support-prompt and intro (at 6 s). Check skip, 1.6 s fallback, no replay on Again or Report. Recheck appearance-dark, appearance-dark-sheet, appearance-dark-dialog and appearance-dark-3d.
- Mac with the release script’s stock and paths: `"$target/xtask" package "$work/pkg" --stock-from "$stock/share/kicad"` then `"$target/xtask" package-check "$work/pkg"`. Expect both demos and credits under the bundle, a successful private PIC open and no backup, lock or cache files.
Deviations from the package: the clock spans the press through live installation. It survives the tab reset. Cancel during reload keeps the already open document. A fresh cancellation returns to Welcome.
KiCad’s pcb_io_kicad_sexpr.h starts 7, 8, 9 and 10 development at 20211226, 20230410, 20240201 and 20250210. The plan listed the last format dates for those releases. No warning for a KiCad 10 development file.
Default first-save storage is incremental. The copy line requires a tagged history or ZIP listing both files. The engine supplies this lookup and shares demo resolution with the packager.
Reference demo payloads total 4,287,013 bytes before notices. Windows size is an estimate. Linux had no unpacked total. December 8 measurements stay historical.
Unsure about: O-L should check long names and copy paths at small widths. Release scripts for Mac, Windows and Linux still request retired start-wizard-kicad. The release owner needs a current first-run scene and KELVIN_REF in its isolated environment.
Dependencies: O-L integrates O2a first. O3a/b/c can use ledger::record, ledger::Event, ledger::Hint and ledger::read. imported.source_version holds only the numeric version.
Integrated through 64aab5da0. On seat-app1 d8bfde881 all seven mutations above failed, then passed when restored. The app, engine, AX and xtask filters passed 56, 4, 13 and 9 respectively. Three app cases stayed ignored.
A temporary check cancelled ECC83, opened PIC and waited for the first worker. PIC stayed open. Another saved the old ECC83 board and extracted the ZIP. The project and board matched the original bytes. A second backup returned None. The 8 s receipt paused for 3 s on hover and expired at 11 s. Disabled backups and incremental history passed.
Staged both demos, credits and a debug CLI on the PC. The demo check opened private PIC via MCP and found no forbidden cache, backup or lock. Release bundle checks remain with the owner.
Inspected all 12 Welcome PNGs in target/ol-proof/run5. Four different MD5s at 1440×900, each unchanged with a project argument. The 960×640 layouts fit. The receipts, both slow loads, old-format notice, first-run-1, first-run-1-old-format, first-run-none, support-prompt and four dark scenes match the list above. first-run-intro at 6 s shows the copper logo and skip hint.
The first-run-3-no-board demo list was labelled as recent boards. Track whether any recent boards existed before the fallback. The corrected first-run-3-no-board shows both demos with “Kelvin found no recent board.” Inspected it, open-old-format-notice-small, first-run-1-old-format-small and first-run-intro-missing in target/ol-proof/run6. The copy path fits at 960 and a missing film goes straight to setup.
Seat-app1 9d11cd6a2 passed 35 focused checks including Escape skipping the film, first-visit key suggestions, the old-format hash and repeat suppression. Matched the bare window and bare Welcome byte for byte. Applied the parent’s intro scene patch to Windows and macOS in f767befe8. Both scripts pass bash -n. The owner retains real package checks.
