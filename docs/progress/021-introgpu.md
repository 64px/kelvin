# 021 introgpu: the first start draws when the GPU window is denied

## Bug
With an empty settings folder the first start plays the intro film, a native video surface. The CPU renderer cannot paint a frame with a native surface (`NeedsGpu::NativeSurface`), so the first frame goes to the GPU thread. When the GPU window cannot attach (`DCompositionCreateDevice2` denied, remote desktops, broken drivers) the window stays cloaked and unpainted. The system calls that hidden window covered, `draw_cpu` then takes the covered branch (no paint), nothing ever asks for another frame, and the film has no deadline once playing.

## Fix
- `crates/app/src/intro.rs`: `poll` drops the film as soon as rune marks `gpu.window.failed` (`fate`, pinned by one test).
- `vendor/rune/src/window/cpu_frame.rs` (`draw_cpu`): a CPU window that has painted nothing yet is not treated as covered, so the frame without the film paints and shows the window. Windows only; no effect once any frame has painted.

## Evidence (PC seat-app2, debug build, empty settings folder, film present via KELVIN_INTRO_FILM; script `~/kelvin-build/021/introgpu/first-start.sh`)
- Before: no first frame in 60 s (log has no `first frame took`, only `try 1 of 3 ... DCompositionCreateDevice2: Access is denied`). Control without the film: first frame at 169 to 341 ms.
- App change only: still no frame; trace showed `Life::Shown { sight: Covered(4) }` and the covered branch at the second `draw_cpu`.
- After both changes: first frame logged 2.7 s after process start with the film (rune: first frame took 1241 ms), 2.0 s without the film.
- Snapshot of the first-run screen (`--scene first-run-1`): `~/kelvin-build/021/introgpu/first-run-1.png`, judged by eye: layout intact.
- Test `intro::tests::a_film_that_plays_is_dropped_...` passes; with the `gpu_failed` arm disabled it fails (left Plays, right Dropped); restored.

## Left
Nothing. On a working GPU nothing changes (no `gpu.window.failed` mark, first frame already painted).
