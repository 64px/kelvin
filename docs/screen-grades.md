# Screen grades

Use these grades for every Kelvin screen. The [design bar](design-bar.md#editor-decisions) sets the current interaction and visual standard. The [implementation plan](plans/2026-12-14-editor-ux.md#verification) explains how to capture the evidence.

Grade the cost to the person doing the task. Inspect changed screens at 1440 × 900 and 960 × 640 in both light and dark. Record the worst grade. Keep missing evidence open. For interaction changes record the input, action, observed result and recovery separately from the PNG grade.

| Grade | Meaning | Example |
| --- | --- | --- |
| A | The task, state and consequence are clear. Nothing needed is clipped, covered or unnamed. Essential information is visible without hover. Every applicable requirement of the current design bar is met. | In `checks-detail`, the selected issue, actual value, limit and affected geometry stay readable together. |
| B | The task works; the faults are small and none misleads: an unclear label, wasted area, a missing tooltip. | `about-version`: clear, but the left button shows a transient "Copied..." label and an "Enter" chip sits inside OK. |
| C | The task is possible but costs the user something: content clipped under a footer, a control that looks live and is not, two values that disagree, engine text, a mode that has no name, a list that hides its length. | `hotkeys`: twelve buttons at one weight in two rows, descriptions cut mid-word ("Return zoom to level prior to last zoo..."), "Cmd+Home" as text. |
| D | The task is blocked or the screen misleads: the primary action is off the window or disabled for no reason, data is wrong or hidden, a placeholder or raw engine text stands where words are needed. | `board-footprint-properties`: the dialog runs past the window, the footer and OK are not on screen; `produce-pcb`: "from %s", "Details: %s", one OK. |
| X | The scene does not show the state its name promises (identical to a neighbour, state off screen, no picture). Not a grade of the product: U0 fixes it before anyone grades. | `vcs-changes` (shows "Not under version control"), `dogbone-corners-no-slots`. |

The bar of this track since the owner's ruling of 2026-12-09: grade A on every product screen, no X. The packages list the screens that cannot reach A and why (for example a canvas that keeps KiCad's colours); the orchestrator decides each. A screen graded C for a cause that a shared package fixes (U1 to U3) is graded again after that package lands, not fixed screen by screen.

## Onboarding

Keep the `grade skip onboarding` tags for the legacy sweep until their consumers migrate. Include every tagged scene in the onboarding review with the same grades. Cover new and returning users, no agent, missing dependencies, no project and recovery. Grade split views in both focus orders. Exercise native window behavior in a desktop session when a PNG cannot show it.

## Known pictures

The black capsule above the top edge of every `pic_programmer` board scene is the lever of footprint P3 (`footprints:40tex-Ell600`, at (175.26, 50.8) mm in `pic_programmer.kicad_pcb:1553-1559`), board geometry above the Edge.Cuts line, not chrome. W1A removes it from the chrome by starting the canvas below the title bar.

## The sweep

Run the [candidate commands](plans/2026-12-14-editor-ux.md#whole-candidate) on the same build you grade. The scene harness uses private designs and settings with networking disabled. A full run starts with every listed scene at 1440 × 900 in light mode at 1×. The [scene contract](../xtask/checks/scene-contract.tsv) adds variants.

| Tag | Extra captures |
| --- | --- |
| `small`, `wide` | 960 × 640 or 2200 × 1200 in light mode |
| `dark`, `x2` | 1440 × 900 in dark mode at 1× or light mode at 2× |
| `matrix` | 960 × 600 and 2560 × 1440 at 1×, plus 1440 × 900 at 2×, each in light and dark |

`--only` matches a substring. `--matrix` limits the run to tagged matrix variants and omits the main captures. Neither substitutes for a full sweep. Missing models or ngspice leave a gap. Report the skipped names and rerun them on a capable machine before sign-off.

The harness checks setup, output, duplicate images, scene names, expected differences, required and forbidden tree text, and repeatability. A passing run still needs a person to inspect the pictures and perform the task. Mark the image grade and the interaction result separately.

### Earlier runs

The determinism probe passes `--at 1`; on 2026-12-09 it caught `import-non-kicad-report` differing between two renders in anti-aliased small schematic text only (every differing pixel within 40 of 255 per channel, nothing structural), which is left to the render track. The `draw-characteristics` pair can also differ by one level in the canvas background between runs (an animation phase at snapshot time); its `scene-identical.txt` line stays until the render track freezes that phase, so a sweep can fail on that pair alone with a stale line. A full sweep at the default `--jobs 2` took 2078 s on MMHV (seat-app2, 2026-12-10).
