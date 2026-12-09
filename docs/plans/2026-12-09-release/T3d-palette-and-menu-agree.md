# T3d The palette and the menus use one name for one command

| | |
| --- | --- |
| Track | Tools and the hand |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group T-C (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: measure first, then a bounded change in two functions with a test that enumerates every menu entry. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group T-C (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 420 changed lines including tests |
| Depends on | T3a, T3b, T3c (it ends the `enable.rs` chain and relies on their `target_of` fixes), O3a (it writes the KiCad-word table and the menu-path meta in the same scoring block) |
| Blocks | none |
| Owns | `crates/app/src/shell/palette.rs` (`runnables`, `search`), `shell/palette/menubar.rs` (`walk`, `groups`), new test file `shell/palette_parity_tests.rs`, `docs/progress/` note for (g) |
| Shares | `shell/palette.rs` with O3a (O3a first: it replaces `KEYWORDS` by `KICAD_WORDS` and adds the menu path to `meta`; this package then edits `runnables`, the merge and the alias scoring). `shell/palette/menubar.rs` with W1B (it reads `bar_rows`; no function overlap). |

## Outcome

- A command that is in a KiCad menu appears once in the palette, under KiCad's menu label and path ("File › Export › Netlist…"), not twice (once under KiCad's label and once under Kelvin's engine title).
- Typing Kelvin's older engine title ("Export footprints to a library") still finds the command: the title is a search alias of the menu entry.
- A test enumerates every entry of every menu bar and asserts it resolves, is listed in the palette of its own view, and shows the same label in both places. The count of exceptions is zero or each exception names its reason.
- The 105 engine commands that no app code names are classified: reached through a KiCad menu entry, reached only as an agent command, or unreachable. The unreachable ones are listed for the owner.

## Findings covered

| Id | Class | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| (e) 42 rows | label differs | Menu label (KiCad's) differs from the palette label (engine title or Kelvin's action name) | `shell/palette.rs:114` `runnables` (engine rows take `def.title`, line 129), `shell/palette/menubar.rs:1147` `groups`; examples `menubar.rs:64-81,195-197,324-340,375-383,506,530-550,646-735` |
| (b) | coverage | 9 menu entries missing from the palette in their view; 318 palette actions in no menu | closed by T3a (Zoom In/Out, 10 rows), T3c (Refresh Plugins, Draw Bezier), Dropped (Measure Tool in Gerber); the 318 are Kelvin's own actions and KiCad actions without a menu entry, not a defect |
| Veteran section 5 | S3 | Words a KiCad user types do not find the command; KiCad's old and menu names are not search strings | `shell/palette.rs:~412-416` scoring block (O3a adds the word table; this package adds aliases and the coverage test) |
| (g) | classification | 105 of 394 engine commands have no literal call site in `crates/app/src` | `crates/engine/src/core/commands.rs` `COMMANDS` |

## How the code works today

The palette search (`palette.rs:379` `search`) builds groups from several sources: `runnables(s, in_view)` (line 114) returns one `Runnable { target, label, name, meta }` per keymap row (`Target::Command(action)`, label from `get_friendly_name`) and per engine command (`Target::Engine(def.name)`, label `def.title`, `name: Some(def.name)`, `meta: ENGINE_META`, ranked below human commands by `ENGINE_RANK`), plus plugins (`natives`). Separately `menubar::groups(s, q)` walks the menu bar of the current view (`bar(s)`, tables `BOARD`, `SCHEMATIC`, ...) and returns one hit per entry with the menu path, whose label is KiCad's `find_action(id).get_menu_label()` or the explicit label of an `L(id, "text")` item. A command that has a menu entry and an engine definition therefore can appear under both names: for example `pcbnew.EditorControl.exportSpecctraDSN` (menu: "Specctra DSN…"; action: "Export Specctra DSN…") and the engine command `board.export_footprints` (menu "Footprints…", engine title "Export footprints to a library"). `menu::target_of` is how a menu id becomes a `Target` (`menu.rs:402`).

The inventory's section (e) lists 42 ids. Class (e) is therefore not 42 defects but one mechanism: two sources, two labels, no merge. The audit did not measure how many palette results are duplicates.

Section (g) is a literal grep: an engine command that is reached through `kicad_actions` (the KiCad ids it serves) or through the dynamic palette form never has its name as a string in `crates/app/src`. Example: `board_item.swap` is reached by `pcbnew.InteractiveEdit.swap`. The inventory itself says all of them are reachable through the palette form. The list is therefore a candidate list, not a defect list.

## Work, in order

1. **Measure.** Write the test of step 4 first as a report: for each view in `[Board, Schematic, Symbol, Footprint, Gerber, Board3d]`, list every `Target` that occurs twice among `search(s)` with an empty query and with each menu label as the query. Commit the counts in the progress file. If the count of duplicates is zero, skip step 2 and keep the test.
2. **Merge by target.** In `search`, after the hits are collected and before the groups are built, drop an engine or action runnable whose `Target` equals the target of a menu hit in the same result (`Target::Engine(name)` or `Target::Command(action)`, compared by value). Keep the menu hit (KiCad's label and path). Give the menu hit the dropped runnable's `label` and `name` as extra search strings: add `aliases: Vec<String>` to `Hit` only if the scoring code needs it; otherwise score the query against the alias at the point where `by_label`, `by_name` and `by_keyword` are computed (`palette.rs:~412-416`) so that the menu hit survives a query that only matches the alias. Decision: the menu label wins because the owner's rule is "KiCad's name stays" (`docs/polish/glossary.md`) and the path teaches the veteran where the command is. Trap: `menubar::groups` is called with the query already; its `walk` filters by the query on the KiCad label only. Add the alias match there (give `walk` the alias list for the entry's target: engine title, action friendly name, `legacy_hotkey_name` from `find_action(id)`).
3. **Menu label for entries that use `L(id, text)`.** Where the explicit menu text differs from `find_action(id).get_menu_label()` only by a missing verb ("Netlist..." under Export), keep the explicit text; it is KiCad's own menu text (KiCad prints the same short label under its submenu). The palette row shows the path, so the verb is there.
4. **The enumeration test** (`palette_parity_tests.rs`): `every_menu_entry_resolves_and_is_listed_once_in_its_palette`: for each view, walk the menu tables (`menubar::bar(s)`), resolve each `A`/`L` item with `target_of`, and assert (a) it resolves to a target other than `Target::Menu` (KiCad actions Kelvin does not have are the `Target::Menu` entries; list them in the test as `KNOWN_STUBS` with their reason: today only `pcbnew.EditorControl.rescueAutosave`, closed by T3a with a visible reason), (b) the palette result for the entry's label contains that target exactly once, (c) the label shown equals the menu label. A failing case prints the view, path and id. This extends `menu_reach_tests.rs`' `a_done_row_of_the_action_ledger_has_no_inert_entry_in_the_menu_bar_of_an_editor`, which already walks the same tables for inert entries; reuse its loop and fixtures.
5. **(g) classification.** Write a throwaway script (not committed) or a `#[test] #[ignore]` that lists the commands in `COMMANDS` with empty `kicad_actions` whose `name` appears neither literally in `crates/app/src` nor in any `A(..)`/`L(..)` id of the menu tables nor in a `Row(.., id, ..)` of `keymap.rs`. Write the list into `docs/progress/<package id>.md` with one of three tags per command: `agent-only` (a command meant for agents, such as `drc.set_severity` or `board.swap_gate_nets`: it stays reachable through the palette form), `has-ui-elsewhere` (a dialog or panel calls it through a table: for example the Checks panel for `drc.exclude`), `unreachable` (no way for a person). Do not add UI for any of them in this package. The owner reads the `unreachable` list.

6. **KiCad's own names find every action.** Add the table's `legacy_hotkey_name` (for example "Get and Move Footprint" on `pcbnew.InteractiveEdit.FindMove`), `get_friendly_name()` and `get_menu_label()` of the action id as alias strings for the matching `Target::Command` and `Target::Engine` runnables and menu hits (a function `aliases(target)` next to `runnables`; engine targets use `COMMANDS[..].kicad_actions`). Score aliases like `r.name` (label score minus 10). Build the alias list once per view change, not per keystroke (design bar section 1: the palette answers in the next frame).
7. **Coverage of the words people say.** Write the test `the_words_of_a_kicad_user_find_their_command` with the table below; run it after O3a's table is in. For each row that fails, add a row to O3a's `KICAD_WORDS` (same shape as its neighbours); do not add a second table.

| Query | View | Must be among the first three hits |
| --- | --- | --- |
| `gerber`, `gerbers` | Board | `Plot` |
| `drill`, `excellon` | Board | `Drill Files` |
| `pick and place`, `centroid`, `cpl`, `position file` | Board | `Component Placement` |
| `bom`, `bill of materials` | Schematic | `BOM` |
| `fill zones`, `fill all` | Board | `Fill All Zones` |
| `unfill zones`, `clear fills` | Board | `Unfill All Zones` |
| `add via`, `place via` | Board | `Place Vias` |
| `copper pour`, `add zone` | Board | `Draw Filled Zones` |
| `add track`, `trace` | Board | `Route Single Track` |
| `diff pair` | Board | `Route Differential Pair` |
| `assign footprints`, `cvpcb`, `footprint assignment` | Schematic | `Assign Footprints` |
| `annotate`, `annotation` | Schematic | `Annotate Schematic` |
| `forward annotate`, `import netlist` | Board | `Update PCB from Schematic` |
| `back annotate` | Board | `Update Schematic from PCB` |
| `pcb editor`, `pcbnew`, `layout` | Schematic | the view switch to the board |
| `schematic editor`, `eeschema` | Board | the view switch to the schematic |
| `gerber viewer`, `gerbview` | Board | `Gerber Viewer` |
| `library manager`, `library tables` | Schematic | `Manage Symbol Libraries` |
| `shortcuts`, `keyboard shortcuts` | Board | `Hotkey` |
| `settings`, `options` | Board | `Preferences` |
| `layers`, `layer manager` | Board | `Appearance` |
| `run drc`, `drc dialog` | Board | `Design Rules Checker` |
| `run erc`, `erc dialog` | Schematic | `Electrical Rules Checker` |
| `find and replace` | Schematic | `Find` |
| `zoom fit`, `fit` | Board | `Zoom to Fit` |
| `ruler`, `distance` | Board | `Measure` |
| `net highlight` | Board | `Highlight Net` |
| `pcb calculator` | Board | `Calculator Tools` |
| `stackup`, `net classes`, `design rules` | Board | `Board Setup` |
| `3d`, `model` | Board | `3D Viewer` |
| `get and move footprint` | Board | the action of that legacy name |

The expected labels are KiCad's menu labels; read each from `find_action(id).get_menu_label()` before fixing a mismatch in the table, and correct the table, not the label.

No comments in code.

## Proof

| Test | What it checks | Kind |
| --- | --- | --- |
| `every_menu_entry_resolves_and_is_listed_once_in_its_palette` (step 4) | over six views | guards the MCP/palette contract (every KiCad menu entry is a command someone can run); fails today for the duplicates and for the 9 rows closed by T3a/T3c until they land |
| `a_title_of_the_engine_still_finds_the_menu_entry` | query "Export footprints to a library" returns the menu entry "Footprints…" under File > Export in the board view | pins the alias rule (hand-written pair) |
| `the_words_of_a_kicad_user_find_their_command` | the table of step 7, about 60 queries | guards the palette's contract with a KiCad user (expected answers hand-written) |
| `every_action_is_found_by_its_kicad_names` | over every action with a Kelvin row, the query `get_friendly_name()` returns its target in the first five hits of its view (a short exception array with reasons for colliding names such as the two `Properties`) | property over many inputs |
| `the_menu_label_wins_when_two_names_exist` | query "Netlist" returns one hit for the schematic export netlist, label "Netlist…", path starting "File" | pins the merge |

Run the measure step before the change and record the counts in the progress file, then after. By hand with `--snap`: the palette scene with the query "export" in the board (find the palette scene in `scene_table.rs`): one hit per command, each with its path; the reviewer counts the rows and checks that none is an engine-titled duplicate.

Commands: `cargo test -p kelvin-app palette_parity`, `cargo test -p kelvin-app palette`, `cargo test -p kelvin-app menu_reach`, `cargo xtask comments`.

## Out of scope

- New UI for engine commands (decided per command by the owner after reading the `unreachable` list).
- The table of words people say ("Gerber", "CvPcb", "Eeschema") and the KiCad-key note on hits: O3a. Step 6 only checks coverage and adds missing rows to O3a's table.
- Disabled reasons (T3a to T3c).

## Owner decisions

1. The `unreachable` engine commands from step 5: build an entry, or leave them as agent-only. Recommendation: leave them; the palette form still runs them. Default if no answer: leave.

## Dropped

- Section (b) "318 palette actions in no menu": not a defect. They are Kelvin-only actions (palette, split view, agent bar) and KiCad actions that KiCad itself offers only by key or toolbar.
- Section (e) as "42 defects": one mechanism, one fix (step 2).
- Section (g) as a defect list: see above; it is classified in step 5.
