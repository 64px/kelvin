# 0.2.2 orchestrator

Plan: `docs/plans/2026-12-20-0.2.2.md` and `docs/plans/2026-12-20-roadmap.md` (owner's files, uncommitted on purpose; lanes read them by absolute path). Owner, 2026-12-20: "can you work on all of these features for 0.2.2". Common brief `~/kelvin-build/briefs/022-common.md`, lane briefs `~/kelvin-build/briefs/022-<lane>.md`, evidence `~/kelvin-build/022/<lane>/`. Lanes in their own worktrees (T3 isolation), linked as `~/Honey/kelvin-wt/022-<lane>`, builds on the PC through `PC_SEAT=<seat> ~/kelvin-build/pc-sh`. Disk watchdog restarted (`~/kelvin-build/021-disk-watch.sh`). No version bump, tag, release or MCP registry publish until the owner says so.

| Lane | Model | PC seat | Task id suffix | Review before merge |
| --- | --- | --- | --- | --- |
| teardrop (from 021-teardrop b1a691857) | GPT-6.3 Astra high (owner, 18:55) | seat-eng2 | e7bc2d6d | orchestrator, file compatibility |
| attach-sim (from 021-attach-sim 33ab391d3) | Opus 5.5 high (escalated in 0.2.1) | seat-app4 | 7f5d1f12 | Astra round 5, security |
| patch-and-lock | Sonnet 5.5 xhigh | seat-ax | 90941109 | |
| converge-stage1 | Sonnet 5.5 xhigh | seat-eng | c8e91aaf | |
| agent-context | Sonnet 5.5 xhigh | seat-router | 86b5c719 | |
| save-as-command | Sonnet 5.5 | seat-app1 | 5e3c7c3b | snapshots judged; Astra optional |
| spice-polish | Sonnet 5.5 | seat-app2 | 47b7d6bd | snapshots judged |
| fab-price-cliffs | Sonnet 5.5 | seat-eng3 | 7b8e4130 | |
| focus-lenses | Sonnet 5.5 | seat-app3 | 15227de4 | snapshots judged |
| speculative-checks (reverted a0aede471) | Sonnet 5.5 xhigh | seat-app5 | f71970f7 | |
| incremental-drc (replaces speculative-checks) | Opus 5.5 high | seat-app5 | 85bd2ff7 | differential test at 0 mismatches |
| release-plumbing (xtask fix, registry prep, update-test checklist; no publish) | Sonnet 5.5 | seat-eng3 | 21923254 | |

Escalation: a Sonnet lane with no commit in 2 h of work, the same review finding twice, a stuck report, or a hand fix moves to Opus 5.5 high on its branch.

Merge: lane head into `main` after the lane's own check and slop checks; I run the batch set on `main` after every 3 or 4 merges (check, slop checks, agent-text, network-check, theme-check, cargo te, the crates touched; roundtrip and api-compare when engine save or IPC paths changed).

## Log

- 2026-12-20 18:45 Eleven lanes started.
- 18:55 Owner: "for teardrop yeah .just get astra 6.3 high to do it". Sonnet teardrop lane (81e3c2b5) cancelled after it merged main (ea104ba46, f5bd84214); its unbuilt T-junction toggle committed as WIP 869d41286. Astra lane e7bc2d6d continues on branch 022-teardrop.
- 19:26 Merged 022-spice-polish (aee5f52c7 -> 473976606): envelope decimation (spike test fails on stride code), split panes, failure-card fixes (Choose model, Show symbol, Add ground); simulator tests 50/0 incl. 7 real-ngspice; lane gates 0; snapshots judged (split, failed-ground). Deviation entry approved by orchestrator. Open: Add ground picks pin 2 of the first V symbol; split setting not saved in the workbook.
- 19:40 Merged 022-release-plumbing (ea482d850): release_documents reads docs/release/<Cargo version>; scripts/mcpb/registry.py (no publish); live-update checklist docs/release/live-update-test-0.2.2.md; xtask readme_claims 3/0, break-checked; lane gates 0. Open for release time: 0.2.2.md and notes, bundles, registry publish, live update test (owner). readme-claims tool count 686 vs 687 to fix in the batch gate.
- 20:00 Merged 022-teardrop (Astra; 2a5609193): T-junction controls in Board Setup and Set Teardrops, immediate regeneration, no duplicate fillets on reopen (saved outline match), undo. engine core/pcb/kiid/offline 1620/0, app 94/0, 2 new tests break-checked. Saved-file review (orchestrator): 15/15 ordinary teardrop blocks byte-identical to KiCad saves; T fillets survive KiCad save as standard zones, no tokens; KiCad DRC equal 9/9 boards; whole-file byte equality not universal (KiCad's own UUID and zone-order variation). Setting board.design_settings.teardrop_t_junction in .kicad_pro, deviation entry present.
- 20:02 Merged 022-focus-lenses (4ef907dfe): 4 lenses on existing dimming, View > Focus Lenses and Cmd+K, chip, Esc clears; StickHub high-speed = 16 USB nets (hand-derived), power rails 4 rails + 11 caps; Unrouted and Missing 3D proven on modified copies (demos have none); 11 new tests break-checked, 353 app + 38 engine pass; lane gates 0; snapshots judged (stick-highspeed, pic-power). Open: View menu flyout not seen in a snapshot; timings debug only.
- 20:18 Merged 022-save-as-command (b81416bae): applied execute scripts recorded per turn; Save as command writes .kelvin/plugins/<slug>/ (up to 4 literal params), hot in Cmd+K; end-to-end test on pic_programmer (reject not kept, ghost, accept, one undo); plugins saved 9/0, agentbar 22/0; break-checked; lane gates 0; snapshot judged (save-command-name). Open: edit-call runs offer no action; live click/Enter not driven (no desktop session).
- 20:39 Merged 022-speculative-checks (81d3288f3): warm refill+DRC after 0.35 s idle once Checks/Refill used; cancel on any input; stamp-matched reuse, stale = 0 (mutation-proven, 6 tests, 13 break-checks); drag p95 unchanged (0.54 vs 0.55 ms). Proof bar partly met: after the warm job finishes Checks 7.7x (pic) / 54x (jetson), Refill 4.8-20x / 11x; at 1 s idle 1.9x / none (debug build, job still running). Priority lowering Windows only.
- 20:53 Merged 022-fab-price-cliffs (d8abcb0bb): cliffs.rs detectors JLCPCB (holes, width, size, density, copper, blind/buried, via-in-pad, extended parts) and PCBWay; OSH Park none by design (area pricing); preflight rows, FABRICATION.md table, Checks rows 'Price cliff: <kind>' after one review round; part import writes hidden JLCPCB Class field; fab 75/0, parts 35/0, 14 cliff tests break-checked; 0 false positives on the clean 2-layer demos. Open: no PCBWay 100x100 tier found; extended-part cliff needs the class field (new imports only); PCBWay spacing not in the app panel.
- 20:55 Owner rejected speculative checks ("every 0.35s you're just rerunning? thats useless") and approved incremental DRC: check only what an edit changed, right after the edit, no idle timer; local checks in the dirty region, net-wide checks for touched nets, refill only overlapping zones, board-wide changes fall back to full; accuracy by a differential test against full DRC after every random edit, ship at 0 mismatches. Reverted the merge (a0aede471). Lane 022-incremental-drc on Opus 5.5 high, seat-app5, brief ~/kelvin-build/briefs/022-incremental-drc.md.
- Gate 1 (spice-polish, release-plumbing, teardrop): CHECK failed on a missing libkelvin_launcher rmeta (the disk watchdog prunes *kelvin* files in deps older than 2 h), not code; slop 0, agent-text 0, settings 0, network 0, ax 291/0, cli ok, api 54/0, plugins 440/0, render 93/0, launcher 7/0, app 1449/0, xtask 142/0; engine 3245/2 (sch_save_as copy test, update archive test), rerun queued.
- 20:59 Owner: "use astra 6.3 and/or neon + astra if incremental drc is unable to work just with opus". Escalation for 022-incremental-drc: if Opus stalls (no commit in 2 h of work, reports stuck, or the differential test will not reach 0 mismatches), move the branch to GPT-6.3 Astra high; for a mismatch Opus cannot explain, Neon (gemini-4-neon high) digs into the cause and hands findings to Astra to fix.
