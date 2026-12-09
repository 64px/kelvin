# O3a KiCad's words in the palette, and "Coming from KiCad"

| | |
| --- | --- |
| Track | First run |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group O-L (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: a bounded table, a key lookup and one list filter, each with named queries and expected results. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group O-L (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 450 changed lines |
| Depends on | O1 (the saved keymap preset), O2b (the ledger) |
| Blocks | none |
| Owns | `crates/app/src/shell/palette.rs` (search and `KEYWORDS`), `crates/app/src/shell/palette_rank_tests.rs`, `crates/app/src/shell/palette/hotkeys.rs` (one filter), the new command in `crates/app/src/shell/keymap.rs` |
| Shares | `crates/app/src/shell/keymap.rs` (new `Action` rows): O2a also adds three palette commands there; both append rows, no reordering. `shell/palette/hotkeys.rs:126` `header`: O1 changes the preset chips to one code path first; this package adds a chip after. Order: O1, O2a, then O3a. |

## Outcome

- A KiCad user types the word they know and finds the command first: "Design Rules Checker", "Fill All Zones", "Update PCB from Schematic", "Eeschema", "Pcbnew", "CvPcb", "Gerber Viewer", "Footprint Editor", "position file", "Plot".
- Typing a key finds what it does: `X`, `Ctrl+Shift+F`, `Cmd+B`, in the active keymap and in KiCad's.
- Each command hit says where it lived in KiCad's menus and, when Kelvin's key differs from KiCad's, both keys.
- **Coming from KiCad** (palette, Help menu) opens the Hotkey List filtered to the keys that differ from KiCad's, so a veteran sees in one list what moved.

## Findings covered

| id | severity | one line | current anchor |
| --- | --- | --- | --- |
| KNOWN-65 (palette part) | S3 | Palette search matches command names only ("position file" finds nothing) | `crates/app/src/shell/palette.rs:37` `KEYWORDS` has four entries; the scoring loop (`search`, from line 395) scores label, KiCad name and keywords only. Still true. |
| research P14, P15 | S2 | No alias, no key search, no menu path in the palette | same anchors; `palette.rs:110` `Runnable.name` already carries KiCad's action id and `:125` labels come from `get_friendly_name`, so KiCad's action names already match. |
| VET veteran list item 3 and 8 | S3 | "Where is X" in KiCad's words; "N keys differ from KiCad" | `docs/audit/2026-12-09/kicad-veteran.md` section "What Kelvin could offer". Not a finding id; the two suggestions are built here. |

## How the code works today

`palette::search` (`palette.rs:395`) splits an optional prefix (`>` commands, `/` menus, `@` parts, `#` nets, `!` checks) from the query. The default scope returns four groups. **Commands**: every `Runnable` (`runnables`, `:120`: the keymap's bindings in the current view, engine commands with `name: Some(def.name)`, plugins) is scored by fuzzy match on its label, on its KiCad name (minus 10) and on `KEYWORDS` entries (plus `KEYWORD_BONUS`), the best four are returned. **Menus** are searched only with the `/` prefix (`menubar::groups`, `shell/palette/menubar.rs:1147`, walking `bar(s)`). A hit carries `meta`, one line shown at its right (`meta(b)` for a binding builds the key caps).

`Keymap` (`shell/keymap.rs`): `Preset::{Kelvin, KiCad}`; `ROWS` are `Row(action, kicad_id, label, group, scope, spec)` with Kelvin's default spec; `kicad_caps(name)` (`keymap.rs:1540`) returns KiCad's default caps for an action id. The Hotkey List (`shell/palette/hotkeys.rs`) lists the rows of the active preset with an editor model `Editor` (`keymap/editor.rs`) and a filter box.

`palette_rank_tests.rs` has 30 common queries and checks the first hit of each.

## Work, in order

1. **A short table of KiCad words.** In `palette.rs` replace the four-entry `KEYWORDS` by a table `KICAD_WORDS: [(&str, Word); ~35]` where `Word` is `Action(Action)` or `Engine(&'static str)` (an engine command name). Decision: hand-written, not generated. The research proposed a generator over the action table, but KiCad's action names already match through `r.name`; what is missing are the words that are not action names: KiCad's program and window names and a few menu words. A table of about 35 lines is cheaper than a generator and each line is checkable. Entries (word, what it must reach; find the `Action` or engine name by `grep -n` in `ROWS` and in `crates/engine/src/core/`):
   - Programs and windows: "Eeschema" and "Schematic Editor" to the schematic view; "Pcbnew" and "PCB Editor" to the board view; "CvPcb" and "Assign Footprints" to the footprint assignment dialog; "Footprint Editor" and "Symbol Editor" to their views; "Gerber Viewer" and "Gerbview" to the Gerber view; "3D Viewer" to the 3D view; "Project Manager" to the welcome screen.
   - Checks: "Design Rules Checker" and "DRC" to run DRC (the Checks panel); "Electrical Rules Checker" and "ERC" to run ERC.
   - Board: "Update PCB from Schematic" (F8 in KiCad), "Fill All Zones", "Unfill All Zones", "Board Setup", "Design Rules", "Net Classes", "Board Stackup", "Plot", "Generate Drill Files", "Position File" and "Footprint Position File", "Render Image" (3D), "Export STEP".
   - Schematic: "Annotate", "Update Schematic from PCB", "Bill of Materials", "Netlist", "Symbol Fields Table", "Schematic Setup".
   - Libraries: "Symbol Library Manager", "Manage Symbol Libraries", "Manage Footprint Libraries", "Configure Paths".
   If a word has no target in Kelvin yet, leave it out and list it in the PR. Trap: a word that matches several commands must put the one KiCad users mean first; keep `KEYWORD_BONUS` as is and check the result by test, not by feel.
2. **Key search.** In `search`, when the query parses as a chord (use `Keybind::new` on the typed text after normalising `cmd`, `ctrl`, `alt`, `shift`, `+`, glyphs `⌘ ⌃ ⌥ ⇧`; a single letter or digit counts only when the query is exactly that character), add hits for every binding whose keys in the active keymap, or in KiCad's default (`kicad_caps`) or the user's `user.hotkeys`, equal the chord. Decision: key hits come after name hits unless the query is a chord with a modifier or a single key typed with a leading `?`; a bare `x` still means the text "x" first (it is a prefix of many names). The reason: a person typing one letter is looking for a command by name far more often than by key, but a person typing `Ctrl+Shift+F` can only mean a key. Hit meta reads "Key" in front, e.g. **Key  X** or **KiCad key  Ctrl+Shift+F**. Trap: do not scan `ROWS` per keystroke on every frame; build a `HashMap<chord, Vec<Action>>` when the keymap changes (`Keymap::new`), store it on `Keymap`.
3. **Menu path and both keys in the hit.** For a `Target::Command` hit, `meta` shows the KiCad menu path (the path `menubar` already knows: reuse the walk that `groups` does to map an `Action` to its entry, cached once per view) as **Place › Footprint**; then, if the active key differs from KiCad's (`kicad_caps`), append **KiCad: A**. In the KiCad preset omit the second part. If no menu entry holds the action, show nothing. Do not add a Menus group to the default scope; the `/` prefix stays.
4. **Coming from KiCad.** Add `Action::ComingFromKicad` (palette name **Coming from KiCad**, no key, also in the Help menu next to About; find the Help menu in `menubar.rs`). It opens the Hotkey List with a new third chip **Differs from KiCad** on (chips are `chip(...)` in `hotkeys.rs:106`; the two preset chips stay). The filter lists rows whose caps in the Kelvin preset differ from `kicad_caps`, plus the rows that are Kelvin-only, with three columns: command, **Your key** (active preset, or the user's own from `user.hotkeys` in the KiCad preset), **KiCad's**. Above the list one muted line: **Kelvin keeps KiCad's names. Alt K switches to KiCad's keys.** (cap glyphs from the keymap). In the KiCad preset the filter shows the rows where Kelvin had to differ (the three dead via keys and the Mac substitutions belong to the keymap package; list whatever the keymap's own table marks as different). `ledger::record(Reopened { from: "coming_from_kicad" })`.
5. **Palette empty state.** `search` with an empty query returns Recent, Suggested and Plugins. Add `Coming from KiCad` as the last Suggested entry only while the ledger says the user has not opened it and the preset is Kelvin (`ledger::read()`); after one use it disappears from Suggested and stays in the palette.

## Proof

Before the change, in a scratch `State` (see `palette_rank_tests.rs` `first`):
- `first(View::Board, "Design Rules Checker")`, `"Fill All Zones"`, `"Update PCB from Schematic"`, `"Pcbnew"`, `"Footprint Position File"`, `"Gerber Viewer"` today return a non-matching first hit or panic with "finds nothing". After: each reaches the target of step 1.
- `first(View::Board, "ctrl+shift+f")` today finds nothing relevant. After: the command bound to it.

New tests (all in `palette_rank_tests.rs`, kind: logic no gate reaches, expectations hand-written from KiCad's menus and key tables, not from the code):
- `kicad_words_reach_the_command_a_kicad_user_means`: ten of the words of step 1 with the expected target. Break: delete one table row, see it fail.
- `a_typed_key_finds_the_command_bound_to_it_in_either_keymap`: `x` stays a text query (first hit is not forced to the key), `ctrl+shift+f`, `cmd+b` and one key only the user's `user.hotkeys` defines (fixture folder). Break: remove the chord branch.
- `hotkey_differences_list_is_the_difference_of_the_two_tables` (a property over all `ROWS`: every listed row has differing caps, every row with differing caps is listed).
No test for the menu-path meta text beyond one fixed example (`Edit › Find`).

Scenes to render (`--snap`): `palette-kicad-word` (query "Design Rules Checker", first hit highlighted with its menu path and keys), `palette-key-search` (query `ctrl+shift+f`), `hotkey-differs` (the Hotkey List with the new chip on). The reviewer must see the menu path and the two keys in the hit without truncation at 1440x900 and at 960x640.

## Out of scope

Changing any key (the keymap package: VET-02, 03, 09, 10). The hint engine (O3c). The agent moment (O3b). A generated table (dropped, see above). Searching help text or documentation.

## Owner decisions

none.

## Dropped

- Research 4.6 "one table, generated, serving three surfaces" is cut to the hand-written word table, the existing Hotkey List and a filter. The generated table would duplicate `ROWS` and `kicad_caps`, which already hold the data, and the hand-written part is the only part that is not data we already have.
- Research 4.9 "Coming from KiCad" as a new searchable page with five sections: reduced to the filtered Hotkey List plus one line. The "Your files" and "Better, and measured" sections are marketing text; the first is on the first screen (O2a), the second would quote the unreproduced scoreboard (see O2b, Dropped).

Not verified: the `Action` names for the table entries, the Help menu location and the existence of a menu entry for every command were not looked up one by one. I did not run the palette.
