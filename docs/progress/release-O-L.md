# Release 0.2.0, group O-L (first run and launch)

Lead: Sonnet 5.5, thread `thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3A15c85449-3296-4689-9513-2741283cd42e`. Orchestrator: `7251b570-c231-4f37-b982-72f0ccc27bd5`.
Branch: `int/O-L` (worktree symlink `~/Honey/kelvin-wt/int-O-L`). PC seat: `seat-app1` only.
Brief: `docs/plans/2026-12-09-release/LEAD-BRIEF.md`.

## Packages

| Id | Builder | State | Lane | Branch | Batch |
| --- | --- | --- | --- | --- | --- |
| O1 | lead | handed over in batch 1; `user.hotkeys` waits for the rule 37 ruling | none | `int/O-L` | 1 |
| L1 | Ember | accepted with two lead fixes, in batch 1; KNOWN-70 stays open for U4m | [O-L L1](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A3ae7b456-2fd6-45cc-ab96-9703a1c2d07f%3Adelegate-task%3Aol-l1-1) | `t3/ol-l1` | 1 |
| O2a | lead (screen, motion), then Ember (states, scenes, wizard removal) | Report and removal verified, checking the merged layout | [O-L O2a rest](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3A8f840595-5174-436c-a2c0-7ac00c227226%3Adelegate-task%3Abd91c48c-aa20-4923-a499-b421a056f020) | `t3/ol-o2a-rest` | 3 |
| O2b | separate worker | received 66b4f0188 | | | |
| O3a | Ember | steps 1 to 4 accepted with lead fixes, batch 2; step 5 and the ledger call wait for O2b | [O-L O3a](t3-thread://v2/16f09624-6259-42f6-9ef6-9975cbb3cab3/thread:delegated-task:command%3Amcp%3Ad859aa6c-3289-4d67-ae06-a4dc1879dc46%3Adelegate-task%3Ab099d6e6-1028-4506-bf95-fbd6ec6bc868) | `t3/ol-o3a` | 2 |
| O3b | Astra | installer reproduction and Preferences in progress, awaiting O2b for ledger events | | | |
| L3 | Astra | implementing focused checks, its full run is the orchestrator's | | | |
| O3c | Ember | waits for O2a, O2b, O3a | | | |
| O3d | Ember | waits for O2a, O2b, O3b | | | |
| L2 | owner | checklist kept current as features land | | | |

## O1 decisions

- `Found` holds the four parts as named fields (`settings`, `keys`, `colours`, `libraries`), not a `[PartFound; 4]` array.
- The port keeps one function for KiCad's traversal, `settings_manager::migrated_files`; `migrate_from_previous_version` and `migrate_library_tables` are gone, because their only caller was the wizard.
- `bring_over` copies the files KiCad's migration takes, goes on after a failure, and never overwrites without a copy in `carry-over-undo/`. A file that Kelvin wrote earlier and that is unchanged since is not backed up again (content fingerprint in the ledger), so Undo after "Try again" leaves nothing behind.
- Libraries off: `bring_over` still creates the stock tables for the ones that are missing, or the first run would return at the next launch.
- Libraries on, Settings off: the user's path variables are added to Kelvin's `kicad_common.json`, because a table is useless without them.
- Kelvin's folder inside KiCad's (`KICAD_CONFIG_HOME` shared): nothing is written and each part reports why. A report, not a panic.
- The old wizard's "Update built-in libraries to KiCad 10" checkbox is removed (the new screen has none); `finish_libraries` lost its flag.
- `user.hotkeys` deviation is in `docs/deviations.md`, "Decided: pending the orchestrator's ruling (rule 37)".

## Notes for O2a (put these in its lane brief)

- Use `carry_over::{scan, bring_over, undo, read_ledger}`; keys came over when Keys was chosen and `report.failed` has no `Part::Keys`; then `s.use_keymap(Preset::KiCad)`. Start fresh: `use_keymap(Preset::Kelvin)`.
- "Try again" may pass only the failed parts: the ledger merges.
- The wizard removal also deletes `start_wizard::previous_version_paths`, `source_contents`, `SourceContents`, `LibrariesMode::CreateBlank` and the "No libraries yet" test cases.

## O2a decisions (lead, batch 2)

- No plate stand-in picture on the canvas before the board loads: the plate is drawn from the same load and would not arrive earlier.
- Board rows use the app's plate pictures (as the welcome screen does), not the light renders of the mockup.
- Check marks fade in; they are not drawn stroke by stroke.
- The pinned button block has no hairline; scrolled content fades under it.
- An agent with its own `kelvin` entry says "keeps its own entry" and is not written: O3b's replace rule does not exist yet.
- Open shows a toast; the rail receipt and "See report" belong to O2b and the Ember lane.
- The intro film still starts on a first run until O2b decides.
- The AI answer is not stored yet (O2b ledger, O3d).
- The sample agent conversation names pic_programmer parts also over the user's own board, as the package says (scene `agent-bar`).

## 2026-12-12 recovery on int/O-L

Astra resumed at `774d411f0`. O2b has a separate worker. Use only `PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-O-L`. No live window, release gate, paid run or push.

- O2a report and removal landed in `4864d29e3` through `deba27aed`. The PC snapshot `484fa05e7` had exactly the tree of `774d411f0`. The seat held it from 18:58:40 to 19:08:42 UTC. No lock steal was recorded. The workspace check finished at 19:00:54. The test log ended at 19:08:32 with 9 + 1,105 + 0 + 3 + 0 passing, 95 ignored and no failures. All seven first-run tests passed.
- Inspected the 20 previews in `~/kelvin-build/release/O-L/batch3` against the five mockups. These predate the Report layout fix. The inherited run left no new build or snapshots. The new render waits on the seat.
- L3 in progress. Reuse Rune's existing scene listing and U0a's PNG decoder. The three recovered prompts match the frozen suite byte for byte. First-step Escape stays on that step per O2a, so the smoke check also uses Start fresh to reach Welcome. The full sweep, clean-machine figures and approvals stay with the orchestrator and owner.


## Batch 3 evidence

On 12 December, seat-app1 held snapshot `77de20655` while the build used the app and AX sources from `774d411f0`. Build passed in 3m58s. Twenty PNGs rendered from 19:30:01 through 19:32:23 UTC. All exited 0. No lock steal or exit 77. [O2a](../plans/2026-12-09-release/done/O2a.md) lists every picture judged, the design audit and remaining dependencies. Evidence and per-step logs are in `target/ol-proof/batch3`. No local builds.

Merged 3f05ae342, kept the wizard deleted and updated six message calls. File-size follows that tree with keymap +8, shell/mod +4 and scene_table +2. Recheck the old format, long scrolling body, report, focused first-run tests and state size before handoff. O2b is next. L3 draft and O3b work are preserved in `target/ol-proof/{l3,o3b}.patch`. O3b reproduced KNOWN-32 on the original source. The two archived originals compare byte for byte. All three L3 tests failed their mutations and passed when restored. The direct xtask commands exited 101, claims rejected the old numbers. No paid or window runs.

## O2b and L3 integration

The seat wrapper ended at 19:42:16 UTC with exit 0. The checkout did not change from 19:25:45 to 19:43:23. Batch 3 integration is `dff615610`. O2b `66b4f0188` merged in `64aab5da0` with the new `first-run-intro` scene and contract. Keep the old wizard and intro scene deleted. T-C acquired seat-app1 at 19:43. The next O-L turn needs focused O2a renders, O2b’s proof list including ECC83 and packaged demos, and L3 dry checks. See [L3](../plans/2026-12-09-release/done/L3.md). No release script edits here.

## Recovery after the second disconnect

The checkout log on seat-app1 went from T-C at 19:43:23 straight to A-3 at 21:24:59 UTC. The earlier retry never started. It left no proof4 status log. No lock steal was recorded. Keep `target/ol-proof/{batch3,before,run1}` for the prior evidence.
The next job is `target/ol-proof/batch5.sh` on seat-app1 after T-C. It independently builds the batch 3 sources, then restores the integration tree for focused checks, mutations, smoke fixtures and renders. Its status log is in `$TMP/ol-proof5` on that seat. Do not rerun completed steps unnecessarily.
O3b is staged separately. O3c and O3d are in the same worktree. O3c's intermediate patch is in `target/ol-proof/o3c-ready.patch`. Use the current worktree for integration. The package records list the unverified steps. Messages go in `~/kelvin-build/release-exec/inbox/O-L.tsv`.

## Recovery at 23:23 UTC

The PC finished after the local connection dropped. Reflog held d8bfde881 from 21:45:24 until 23:21:41. No steal logged. The wrapper exit was lost and status.log stops at dup-fn. Individual logs in target/ol-proof/run5 show a successful build, workspace check, 16 expected mutation failures and 82 restored passes with 3 ignored. All 44 PNGs inspected. See the package records. Claims rejected the old figures. The 3 theme errors were a lower dialog count and two off-grid values.
O2a dff615610 failed on toast_with_action. Retry e98995911, the one-line repair. Batch 6 also checks smaller file budgets, the corrected demo lead, bare Welcome, the three scenes obscured by Welcome and the missing film path. The script is target/ol-proof/batch6.sh. A-3 has the seat, then T-C, then O-L. No local build or desktop.

## 13 December, 00:09 UTC

Seat-app1 held 9d11cd6a2 from 23:57:53 to 00:09:43. Wrapper exit 0, final source diff clean, no checkout change or lock steal. O2a e98995911 built, 9/9 focused checks passed, 6 captures reviewed. Integration passed 35/35 after the tighter AI query failed on board.inject_marker in the previous code. Reviewed all 12 additional PNGs in target/ol-proof/run6. Welcome honesty passed 6 frames. File-size, comments, dead-pub, swallow, dup-fn and test-bar passed. Applied the parent's release script patch at f767befe8.
Theme-check now has one frame-touch budget error. The next turn after A-3 and T-C covers the off-frame report writer, listener shutdown, scene and smoke allowances and G6 package response handling. Run target/ol-proof/batch7.sh through pc-sh. Notify root before releasing that turn. A-3 received the last release.

## 13 December, 00:42 UTC

Seat-app1 d9766cca2 stayed on the same checkout from 00:31:52 to 00:42:17. The wrapper and final diff exited 0. No lock steal. Logs in target/ol-proof/run7. The workspace check passed with warnings. All seven source checks passed, including theme-check with zero problems. Five app checks passed including a live loopback peer through instant AI off/on and report privacy. App changes in f3ae9cd0c. O3c and O3d are ready for integration. Keep the parent’s focus_rect and pin_in_focus calls under the AI guard.

G6 is separate. Disabling duplicate detection failed the package test. Restoring it passed. The packaged demo opened, but its next simulator query failed with RPC -32000 because open was still running. The retry in target/ol-proof/batch8.sh uses the same Windows binary from ol-proof7/pkg/bin and serial requests. Root has the next turn, then T-C. No desktop, paid or release checks here.

## G6 retry prepared

T-C took app1 at 00:42:30. Root has priority for integration if still needed. The serial checker and revised mutation test are in the worktree. Keep them uncommitted until verified. From int-O-L run the following once the seat reservation clears.

```sh
PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-O-L "$(cat target/ol-proof/batch8.sh)"
PC_SEAT=seat-app1 ~/kelvin-build/pc-sh int-O-L --peek 'cd "$TMP/ol-proof8"; cat status.log; tail -20 focused.log'
```

Expect red 101 for the ID mutation, focused 0 with two passes, bars 0 and clean 0. Confirm no lock steal or checkout change before accepting. Preserve the ol-proof7 binary until the retry. Commit xtask/src/package.rs, done/L3.md and this log and post the resulting SHA. The local target directory holds 30 MiB of evidence.

## O2b demo follow-up prepared with G6

Root now holds the next app1 turn. Start no run before root posts release. T-C requested the slot after O-L. Batch 8 above now includes the demo changes and backup proof. Run it once, expect red and demo-red 101, all other steps 0. Verify the named mutations, backup and both packaged saves, installed-before and installed-after counts and hashes, clean tree, wrapper status, checkout and lock history. Pull only logs and four PNGs from ol-proof8 and inspect first-run-3-no-board at both sizes plus first-run-3 and first-run-none. The CLI fallback builds only if ol-proof7/pkg/bin/kelvin.exe was reclaimed. Include new project_manager/demo.rs in the commit. Separate G6 and O2b commits, then update records and inbox. No PC job started in this follow-up. Local bash -n and diff checks passed.

## 13 December, 01:32 UTC

Seat-app1 5b9b933b1 held from 01:18:54 to 01:32:06. Clean source diff, no checkout change or steal, wrapper 0. Released to T-C and notified root. In aacc5ce15 the app compares against the cached demo root without canonicalizing ordinary paths. This detects installed paths and Windows case differences. An external symlink into stock is outside the lexical check. See done/O2b.md and target/ol-proof/run8 for 16 app and 3 engine passes, the failing copy mutation, all seven source checks, 45 matching hashes and four inspected PNGs. The earlier Windows heap crash reported on the integrated suite remains unexplained. It did not occur during these focused tests.

The package ID mutation failed and the restored ID test passed. The real demo probe got past the concurrent call failure, then reported that sim_ngspice requires level all. Only the package simulator query now opts in. Run target/ol-proof/batch9.sh like batch8.sh after T-C releases and drive C clears the floor. Inspect focused.log for two passes and status.log for clean. Notify T-C and root immediately at release. Real-window smoke, full packages, complete scene sweep, public claims, human and paid checks remain external. Shell syntax passed for macOS and Linux smoke and Windows and macOS packaging.

## 13 December, 01:45 UTC

G6 correction 99a4bf7ec. Seat-app1 held snapshot 09f5fa486 from 01:42:00 to 01:45:07. The local tree matched 33787194a. No lock steal or checkout change. Wrapper and source diff exited 0. Only package::ol_demo_payload ran, 1 passed, 116 filtered. The saved Windows CLI opened the private PIC, then resolved the staged DLL. Negative checks and platform limits are in done/L3.md. Logs in target/ol-proof/run9. Root and T-C received the release notice and the updated cache hold. No O-L job remains.

## 13 December, installed demo aliases

d7a04af06 resolves projects before deciding what to copy at startup, on open, on revert and on external reload. Interactive checks run on the existing worker. Sessions retain immediate opens in private scratch. Ordinary files keep their original paths. The copy refuses embedded links and Windows reparse points, and checks the existing destination ancestor before creating a folder. d74d8d298 requires the shared Explained and say_error API from 0869b0b0c. This branch predates that API. Apply the two commits together on the integration tree. The combined code patch passed git apply --cached --check against 0869b0b0c in a temporary index. No checkout or merge.

The Mac fixture in target/ol-proof/aliases/path-probe.log reproduced the lexical false positive for demos/../other and false negatives for a directory alias and renamed project symlink. Rustfmt parsed the six files and the mutated source. The shell syntax and whitespace checks passed. No builds, seats or GUI. The Rust tests have not run. Root can pass ~/kelvin-build/release-exec/studio/ol/demo-boundary.sh to its combined PC batch. It restores the source after the mutation and requires three named regressions to fail, then six passes including the original copy and revert tests. The Windows directory test uses a junction. If Windows denies file symlink creation with error 1314 the log reports that case separately. Verify that case on Unix.

### 13 December, L3 package evidence

`027902940` separates the pre-demo rehearsal from release measurements. The draft stays pending until the owner records archive bytes and SHA-256 for all three platforms and the freshly extracted Windows folder byte count. README still says 354 MB. Check that figure against the new build. G12 compares recorded claims. G6 needs actual archives and SHA256SUMS. No builds or tests ran in this pass. Diff checks passed.

Root can filter xtask tests by `package_claims_reject_the_rehearsal_download_and_the_unmeasured_demo_folder`. In xtask/src/readme_claims.rs delete `folder_claim(notes, unpacked, true)?;` and expect failure on the 705 MiB claim. Restore, then change `"MB" => 1_000_000.0,` to `"MB" => 1_048_576.0,` and expect failure on 90 MB for 90,169,749 bytes. Restore and expect a pass. Fresh scoreboard and final package checks remain with root.
