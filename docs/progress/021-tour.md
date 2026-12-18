# 021 tour: guided tour inside onboarding

Lane `tour` of Kelvin 0.2.1. Branch `021-tour`. PC seat `seat-app2`. Review packages: `~/kelvin-build/021/tour/review-<N>/`.

## Status (2026-12-18, 19:25 GMT)

Checkpoint 1 written: `~/kelvin-build/021/tour/review-1/` (storyboard of ten screens on real renders, exact copy, motion spec, entry point, chrome spec, open questions). No tour code yet.

## Done

- Read the brief, plan, design bar, screen grades, first-run code, theme tokens, Rune tooling (`--script`, `--at`, `--strip`, `--crop`, `--tree`).
- Baseline build of `kelvin-app` on seat-app2 (6 min, cold incremental). Baseline PC renders of pic_programmer scenes: `~/kelvin-build/021/tour/base/`.
- Demo scan with scene `drc` (light, 1440 x 900): pic_programmer 0/0, stickhub 0/0, video 0/0, ecc83 0 errors 2 warnings, interf_u 2/0, sonde xilinx 0/1, microwave 8/16, multichannel 12/91, cm5_minima 2/169, tiny_tapeout 21/721, vme-wren 41/405, openair-max 226/253, royalblue54L_feather 237/46. Only an in-memory fixture gives pic_programmer findings (it deletes four tracks), so it is not used.
- Headless snapshots of the installed Kelvin 0.2.0 app (`/Applications/Kelvin.app/Contents/MacOS/kelvin-app`, no window, no cargo) on a private copy of ecc83 served as backgrounds for the storyboard.

## Decisions

- Tour board: ecc83 (small, schematic, two real DRC warnings), always a scratch copy in a parked tab, so the user's board is never touched and replay works with any project open.
- The tour starts on the live shell after the first board opens (`receipt::installed`), not inside the first-run panel. The receipt toast is held until the tour ends.
- Teaching steps use a ring and a card, no scrim, so the board stays lit and usable. A 10 percent veil only behind the centred cards (welcome, connect, done).
- The palette demo is a non-modal replica built from the real palette view, because the real palette is a modal and would make the tour card inert.
- Agent steps are removed when AI is off. The agent demo proposal is a real `propose` of a 1 mm move of R2, labelled Example; Accept and Reject are disabled during the tour.
- Key caps come from `s.keymap.caps(action)`; defaults checked in `keymap.rs`: Mod+K search, Mod+J agent bar, X route, Alt+C Checks, Mod+Shift+\ split.

## Blocked and resolved

- 19:10 GMT: `pc-sh` exit 75 (drive C 5.5 GB free, floor 10 GB). No build was run. At 19:23 drive C showed 26.8 GB free. Storyboard work did not need the PC.

## Remaining

Rune tour module (`crates/app/src/tour/`), step table, placement solver, scenes, `Action::TakeTour`, Help and palette entries, ledger event, `receipt::installed` hook, light and dark captures of every step, frame strips of every transition, frame-time probe, the four tests of the verification bar (each broken once), gates (`cargo check --workspace --all-targets`, comments, file-size, dead-pub, dup-fn, swallow).

## Open (from the checkpoint 1 README)

Ring without scrim; card placement vs a fixed station; step 3 has no demo; connect step is words only; ecc83 shows "40 board updates from the schematic" and "Edited" after DRC; generic centred cards; Rune pin-spring glide is unproven (fallback: per-frame interpolation in `poll`).
