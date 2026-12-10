# Screen grades

The one definition of grades A to D and X for every screen of Kelvin. The reviewer of every U package applies it to the pictures of `cargo xtask scenes`. The gate is `cargo xtask scenes`; this file says what the pictures mean.

A reviewer grades a screen by what it costs the user, not by finding severity (the consolidator's check showed that "any S1 means D" did not reproduce the examiners' grades: 22 of 48). Grade at 1440x900, light. For a screen that a package changes, also grade at 960x640 and in dark: the screen's grade is the worst of the three.

| Grade | Meaning | Example |
| --- | --- | --- |
| A | A user finishes the screen's task first time. Nothing is cut, covered, misspelled or unnamed; every state is readable without hovering; it meets `docs/design-bar.md`, including every row of section 8 (U0f) that a picture can show: rows 28 pt with a 6 pt radius, fields as a quiet fill, one filled near-black action, colour only on data, three text sizes, tabular figures. A screen graded A could stand next to `docs/design-bar/window-checks.png`. | `sheet-view-palette`: the palette lists commands, and the disabled "Show Datasheet" says why ("Select a symbol first."). |
| B | The task works; the faults are small and none misleads: an unclear label, wasted area, a missing tooltip. | `about-version`: clear, but the left button shows a transient "Copied..." label and an "Enter" chip sits inside OK. |
| C | The task is possible but costs the user something: content clipped under a footer, a control that looks live and is not, two values that disagree, engine text, a mode that has no name, a list that hides its length. | `hotkeys`: twelve buttons at one weight in two rows, descriptions cut mid-word ("Return zoom to level prior to last zoo..."), "Cmd+Home" as text. |
| D | The task is blocked or the screen misleads: the primary action is off the window or disabled for no reason, data is wrong or hidden, a placeholder or raw engine text stands where words are needed. | `board-footprint-properties`: the dialog runs past the window, the footer and OK are not on screen; `produce-pcb`: "from %s", "Details: %s", one OK. |
| X | The scene does not show the state its name promises (identical to a neighbour, state off screen, no picture). Not a grade of the product: U0 fixes it before anyone grades. | `vcs-changes` (shows "Not under version control"), `dogbone-corners-no-slots`. |

The bar of this track since the owner's ruling of 2026-12-09: grade A on every product screen, no X. The packages list the screens that cannot reach A and why (for example a canvas that keeps KiCad's colours); the orchestrator decides each. A screen graded C for a cause that a shared package fixes (U1 to U3) is graded again after that package lands, not fixed screen by screen.

## Onboarding

Scenes tagged `grade skip onboarding` in `xtask/checks/scene-contract.tsv` (the welcome and first-run pictures, `intro`, `start-wizard*`, and the blank-project scenes `board-new`, `sheet-new`, `symbol-new`, `footprint-new`, `board-dense`, `project-long-name`) stay in the sweep, so the gate sees a picture, but no U package grades or fixes them: the orchestrator redesigns onboarding. Scenes for a second editor window are not graded (separate windows are no longer the default); scenes for the split view (`split-schematic-board`, `split-board-3d`, named by the W track when the split lands) carry `needs W3A` in the contract when they arrive and are graded like any other screen.

## Known pictures

The black capsule above the top edge of every `pic_programmer` board scene is the lever of footprint P3 (`footprints:40tex-Ell600`, at (175.26, 50.8) mm in `pic_programmer.kicad_pcb:1553-1559`), board geometry above the Edge.Cuts line, not chrome. W1A removes it from the chrome by starting the canvas below the title bar.

## The sweep

`cargo xtask scenes` renders every scene of `kelvin-app --list-scenes` at 1440x900, scale 1, light, runs two renders at a time by default (`--jobs N`), and fails on a missing PNG, a scene set-up line in stderr, an undeclared group of identical pictures, an unmet `differs` or `shows` rule, a contract line that names a scene that does not exist, and a determinism probe (the first 20 scenes rendered twice must match byte for byte). Scenes tagged `extra` also render at 960x640 (`small`), 2200x1200 (`wide`), dark, or scale 2 (`x2`). A scene whose design is `none`, `blank`, `cm5_minima` or `longname` opens that design instead of `pic_programmer`; every scene gets a private copy of the design folder and a private settings folder, and `KELVIN_OFFLINE=1`. A scene tagged `needs ngspice` or `needs models` is skipped loudly on a machine without the library; the run then fails unless `--allow-skip` is passed. The determinism probe passes `--at 1`; on 2026-12-09 it caught `import-non-kicad-report` differing between two renders in anti-aliased small schematic text only (every differing pixel within 40 of 255 per channel, nothing structural), which is left to the render track. The `draw-characteristics` pair can also differ by one level in the canvas background between runs (an animation phase at snapshot time); its `scene-identical.txt` line stays until the render track freezes that phase, so a sweep can fail on that pair alone with a stale line. A full sweep at the default `--jobs 2` took 2078 s on MMHV (seat-app2, 2026-12-10).
