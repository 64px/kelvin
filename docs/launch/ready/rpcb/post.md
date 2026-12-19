# Title

I built a PCB editor with board, schematic and 3D in one window. Save the board and open it straight back in KiCad 10

## Body

This is Jean-Pierre Charras’s PIC programmer from the KiCad demos. I made the editor, Kelvin.

I wanted the schematic next to the layout without juggling windows. In the second shot I’ve got U3 selected in both. Open a .kicad_pcb, edit it, save it and reopen the same file in KiCad 10. No export step.

On a different KiCad demo, Antmicro’s Jetson AGX Thor baseboard, command-line DRC without a zone refill took 29.0 s in KiCad 10.0.8 and 1.39 s in Kelvin. Same violation count. Median of three runs after warm-up, Windows, i9-13900K, Kelvin perf build. KiCad ran first each time.

Kelvin is a free Rust port of KiCad (GPL-3.0-or-later). Credit goes to KiCad’s contributors. I’m not affiliated with the project.

AI wrote most of the code. Kelvin works offline without AI or MCP.

Early beta. Windows and Linux binaries are unsigned, and the autorouter is rough on dense boards. Keep your original and recheck DRC in KiCad before fab.

[Downloads](https://trykelvin.app) · [Source and benchmarks](https://github.com/hridaya423/kelvin#speed)

Could you try it on a copy of your messiest board and tell me where it differs from KiCad?

## Gallery captions

1. Jean-Pierre Charras’s PIC programmer in Kelvin. I’ve selected U3, the 7805 near the top left. Its footprint details are on the left and DRC is on the right.
2. Same U3 in split view. Pin 1 on the schematic is the square pad on the board.
3. I took four track segments out of a copy to show what Checks catches. The orange ring marks the open end of the trace from U3’s pin 1.
4. ⌘K, then “tune”. You can also press 7 to tune a single track.
5. Trying a 135 mm target next to the 28-pin socket. This is the preview, before I click to place it.
6. Back to the whole board in the 3D tab. That’s U3 next to the green power connector. Kelvin used simplified shapes for 54 parts here.

## Editor notes (not for posting)

Upload the six numbered PNGs in order. All six show [Jean-Pierre Charras’s PIC programmer](https://gitlab.com/kicad/code/kicad/-/tree/10.0.8/demos/pic_programmer) in the [Kelvin 0.2.0 release](https://github.com/hridaya423/kelvin/releases/tag/v0.2.0) on the Mac mini. Kelvin rendered each whole window with `--size 1280x800 --scale 2 --snap <file.png>` in the default light theme. The PNGs are 2560 × 1600, with no cropping, upscaling or added graphics.

| File | Why it made the cut |
| --- | --- |
| [01-board.png](01-board.png) | The whole board fits between U3’s details and Checks, with the tools below. |
| [02-cross-probe.png](02-cross-probe.png) | Both panes show U3 clearly enough to match its three pins. |
| [03-checks.png](03-checks.png) | The selected warning, broken trace and segment coordinates are visible together. |
| [04-command-palette.png](04-command-palette.png) | Searching for “tune” shows how to find the tool in the next shot. |
| [05-length-tuning.png](05-length-tuning.png) | The meander and live length sit side by side before placement. |
| [06-3d.png](06-3d.png) | U3 and the sockets are easy to find again. The model notice stays visible. |

Shot 1 ran DRC with the default zone refill. Shot 3 used `checks-drc`, which deletes one track segment on each of four nets before running DRC. The [Windows CLI benchmark](https://github.com/hridaya423/kelvin/blob/main/docs/speed/scoreboard.md) used the Jetson board without a refill. Neither screenshot shows that benchmark.
