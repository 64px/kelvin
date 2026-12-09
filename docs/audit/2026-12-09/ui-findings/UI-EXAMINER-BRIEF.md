# Brief: examine Kelvin's screens for every interface, UI and UX fault

Kelvin is a PCB design tool for macOS, Windows and Linux: a reimagined KiCad. Its first users are engineers who have used KiCad for years. The owner opened the app and judged it: the look is acceptable and could be much better, the user experience is "atrocious", it is "not usable for a user". The owner has very high standards: think of the care in Linear, Figma, Arc, Things, Blender 4. Your job is to find every fault on the screens you are given, so that cheaper models can fix them from your notes alone.

## Limits

- You look at pictures and write one findings file. Edit no source file. No `git` writes, no `cargo`, no builds.
- Never start `kelvin-app` or any binary yourself. The only way to render a screen is `~/kelvin-build/audit/ui/snap-scene.sh` (it runs a headless wrapper that cannot open a window). One render at a time.
- Start no sub-agents. Ask the user nothing.
- Never end your turn before every screen of your batch has a row in your file. No progress-only message. Write the file after every 10 screens, so nothing is lost if your context is compacted. After a compaction, read your own file to see where you were, and go on from there.

## Material

- Your batch: the scene names in `~/kelvin-build/audit/ui/buckets/<batch>.txt`, one per line.
- The pictures: `~/kelvin-build/audit/ui/snaps/light/<scene>.png`, 1440 by 900 points at scale 1, light theme, the demo project `pic_programmer` loaded unless the scene stages another state. Open each with your file reading tool and look at it. A scene with a `.err` file and no picture failed to render: record that as a finding and quote the last lines of the `.err` file.
- A scene is one staged state of the app (a screen, a dialog, a panel state, a tool in mid-use). The code that stages a scene is found by its name: `grep -rn '"<scene>"' /Users/hridyaagrawal/Honey/kelvin-wt/audit/crates/app/src/shell/scene_table.rs`, then the function it names. The view code is under `/Users/hridyaagrawal/Honey/kelvin-wt/audit/crates/app/src`. Read the code when you need to know what a control does or to name the file to fix. Read only in that worktree.
- The project's own standards: `/Users/hridyaagrawal/Honey/kelvin-wt/audit/docs/design-bar.md`, `docs/polish/principles.md`, `docs/polish/glossary.md`. Read all three first. They are the floor, not the ceiling.
- To render a scene another way (do this for at least one screen in five, and for every screen that looks fragile):
  - small window: `SIZE=960x640 ~/kelvin-build/audit/ui/snap-scene.sh ~/kelvin-build/audit/ui/snaps/extra-<batch>/small <scene>`
  - dark theme: `THEME=dark ~/kelvin-build/audit/ui/snap-scene.sh ~/kelvin-build/audit/ui/snaps/extra-<batch>/dark <scene>`
  - sharp detail: `SCALE=2 ~/kelvin-build/audit/ui/snap-scene.sh ~/kelvin-build/audit/ui/snaps/extra-<batch>/2x <scene>`
  - wide window: `SIZE=2200x1200 ...extra-<batch>/wide <scene>`
  - with where macOS draws the window's close, minimise and zoom buttons: append `--chrome` after the scene name.
  - a larger board: `DESIGN=$HOME/kelvin-build/audit/proj/cm5_minima/cm5_minima.kicad_pro ...` (also `stickhub`, `complex_hierarchy` under the same `proj` folder; check the file name with `ls`).

## How to judge one screen

For each picture ask, in this order:

1. **What is the user here to do?** Name the task. Is the one main action obvious within a second? How many steps from the main screen to here and to done? What would a KiCad user expect to find here that is missing or moved (KiCad 10 source for comparison: `~/kelvin-ref/kicad`)?
2. **Is anything broken?** Blank or grey areas where content belongs, missing previews, placeholder or test text, wrong or stale data, a control that cannot work in this state but looks enabled, text cut off or overflowing, items overlapping, a panel or overlay covering what the user is working on, clipped shadows, a scroll area with no way to tell it scrolls, rendering artefacts, wrong icons, icons at mixed sizes.
3. **Layout and rhythm.** Alignment to a common edge and baseline; spacing that follows one scale (the app uses a 4 point grid); equal things looking equal; grouping; density that fits an expert tool (neither cramped nor wasteful); the reading order; what the eye lands on first and whether that is the right thing; dead space; how the layout holds at the small and the wide window.
4. **Hierarchy and type.** Too many sizes or weights, a label louder than its value, low contrast (grey on grey, thin light text), numbers not aligned in columns, units missing, truncation with no tooltip.
5. **Colour and states.** Does selected, hovered, pressed, focused, disabled, error and warning each look different and mean the same on every screen? Colour used with no meaning or one meaning shown two ways. Dark theme faults.
6. **Platform.** On macOS: the top bar against the window's close, minimise and zoom buttons (overlap, vertical misalignment, a bar that floats where a title bar belongs, no room to drag the window), button order in dialogs (cancel left, main action right), dialogs that should be sheets or popovers, shortcut glyphs (⌘ ⌥ ⇧ ⌃, never "Ctrl" or "Alt"), a control that imitates another platform.
7. **Words.** A label that does not say what happens, jargon, two names for one thing, an error with no next step, a title that repeats its menu item.
8. **Feedback and safety.** Can the user tell what the app is doing, what just changed and how to undo it? Destructive actions guarded? Long work with progress and cancel? Empty states that say what to do?
9. **Consistency across screens.** The same control drawn two ways, the same action in two places, dialogs with different paddings, different button styles or orders, different list row heights. Keep a running list as you go: these systemic faults matter most.
10. **Could this screen be removed, merged or made unnecessary?** A dialog that could be inline, three clicks that could be one, a setting nobody needs. Say so, with the better design.

Be hard to please. "Fine" is not a grade a screen earns by having no bug: it must be clear, calm and fast to use. But do not invent faults: every finding must be visible in the picture you cite or provable in the code you cite.

## What to write: `~/kelvin-build/audit/ui/findings/<batch>.md`

Part 1, one row per screen of your batch, in the order of your list (this table must be complete):

| scene | what it shows (5 to 10 words) | task of the user | grade | finding ids |

Grades: A (release quality), B (small faults), C (poor: confusing, cluttered or inconsistent), D (broken: unusable, wrong or blank), X (did not render).

Part 2, the findings. One block each:

```
### UI-<batch>-<NN> <one-line title>
- Severity: S1 (broken or blocks the task) | S2 (confusing, slows the user, looks wrong) | S3 (polish)
- Kind: broken | layout | hierarchy | colour-state | platform | words | feedback | consistency | flow | missing
- Scenes: every scene of your batch that shows it
- Where: the region of the picture (for example "top bar, left, x 75 to 700, y 12 to 47") and the view code path:line `function` if you found it
- What is wrong: what the picture shows, exactly
- Why it matters: what the user loses
- Fix: the concrete change (sizes in points, the wording, the new place), and its size S, M or L
- Seen in: the picture file(s) you looked at, including any extra render
```

Part 3: systemic faults (one entry per pattern, with every scene that has it and one fix for all); the ten screens of your batch that most need a redesign, each with a short description of the better design; and the extra renders you made with what each showed.

Final message: the path of your file, the count of screens per grade, the count of findings per severity, and the five worst findings in one line each.
