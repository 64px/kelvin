# 021 tour: guided tour inside onboarding

Lane `tour` of Kelvin 0.2.1. Branch `021-tour`. PC seat `seat-app2`.

## Status (2026-12-18 19:15)

- Read the brief, plan, design bar, first-run code, theme tokens, Rune tooling.
- Baseline build of `kelvin-app` on seat-app2 passed (6 min). Baseline snapshots of today's screens: `~/kelvin-build/021/tour/base/`.
- Demo scan (scene `drc` on KiCad demos, light, 1440x900): pic_programmer 0/0, stickhub 0/0, video 0/0, ecc83 0 errors 2 warnings, interf_u 2 errors 0 warnings, sonde xilinx 0/1, microwave 8/16, multichannel 12/91. Only the in-memory `checks-drc` fixture gives pic_programmer findings, so the tour needs a demo that has real findings.
- **Blocked on disk at 19:12:** `pc-sh` exit 75, drive C at 6.7 GB free (floor 10 GB), falling (40 GB at 18:57). No build or snapshot run since. Design and code writing go on without compiling; builds resume when drive C is above the floor.

## Decisions

(see the checkpoint READMEs under `~/kelvin-build/021/tour/review-<N>/`)

## Remaining

Everything after the baseline: storyboard, tour module, scenes, frame strips, tests, gates.
