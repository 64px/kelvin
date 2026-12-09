# U3d Key names by platform: no "Ctrl", "Alt" or "Cmd+" in a string

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1 (one function exists after W1B; the rows are listed). The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | S, about 150 changed lines (19 copy rows and the text paths of UIT-45) |
| Depends on | W1B, T2b, U0f |
| Blocks | none |
| Owns | `crates/app/src/preferences/pages.rs` (rows COPY-0003 to COPY-0017), `shell/hud.rs:61`, `fields_table/view.rs:231`, `shell/palette/form_table.rs:141`, `shell/keymap/editor.rs` rows that T2b leaves, the table-properties and jobset strings of UIT-45 |
| Shares | `shell/keymap.rs` (the `mod_name()` and `alt_name()` functions are W1B's), `shell/keymap/editor.rs` and `shell/palette/hotkeys.rs` (T2b). This package only calls what they add. |

## Ruling of 2026-12-09: words changed by the window revision

This package was written before the window track was revised to the approved layout. Read it with these changes; nothing else in it changes.

- "Status bar" means the readout rail (W3D): 26 pt, at the bottom of the window between the side panels.
- "Checks card" and "Checks panel" mean the Checks tab of the bottom dock (W3B).
- The History pill is on the rail (W4A).
- A mode chip sits on the rail, left of the last action (W3D).
- The footprint editor's toolbar is docked in the title bar band like the board's tool strip, not in a row of its own (W1A).
- Scene names of the split view are those that W5A registers; the old names stay as aliases.
- There is no second window per editor (W2A to W2C are deleted); a scene that showed one is replaced by a split-view scene.

## Outcome

- No string in the app contains the words Ctrl, Alt, Cmd, Command or Option: key names come from the platform formatter (`keycaps`, `mod_name()`, `alt_name()`), so the Undo hint, the modifier pickers, the mouse and wheel pages, the status bar and the table help read "Cmd+Z", "Option" and "Cmd+Enter" on a Mac and "Ctrl+Z", "Alt" on Windows.
- The 12 hotkey row labels "Grid 1 (Alt+1)" lose the parenthesis; the bound key is shown by the keycap column.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b2-44 | S2 | Table dialog prose says "Ctrl+Enter" on macOS and repeats the label "Width" for two different settings | `scene_table.rs:909` `table-properties` | UIT-45 |
| UI-b2-119 | S2 | Hotkey strings use text "Cmd+Home / Shift+F9" here but ⌘ glyph chips in menus and palette | `scene_table.rs:1065` `hotkeys` | UIT-45 |
| UI-b5-21 | S3 | Palette layer shortcuts use bare "+" / "−" and arrow glyphs that do not read as keys | `scene_table.rs:1849` `gerber-palette` | UIT-45 |
| UI-b5-23 | S2 | "Ctrl" and "Alt" written as words on macOS | `scene_table.rs:1856` `preferences-mouse` | UIT-45 |

### Rows of the copy sweep that this package carries out

| Row | Fault | Where | String as written | Replacement |
| --- | --- | --- | --- | --- |
| COPY-0001 | MOD | `app/src/fields_table/view.rs:231` | `Ctrl+Z` | Show the bound key through the keymap formatter (Cmd+Z on macOS) |
| COPY-0002 | MOD | `app/src/shell/palette/form_table.rs:141 (text changed, find by the proposed text)` | `Ctrl+Enter breaks the line (shown as \n).` | `Cmd+Enter` on macOS via the platform modifier name |
| COPY-0003 | MOD | `app/src/preferences/pages.rs:230` | `Ctrl: Highlight net (for pads/tracks)` | Platform name: `Command: Highlight net (for pads/tracks)` on macOS |
| COPY-0004 | MOD | `app/src/preferences/pages.rs:114` | `Alt` | `Option` on macOS |
| COPY-0005 | MOD | `app/src/preferences/pages.rs:114` | `Ctrl` | `Command` on macOS |
| COPY-0006 | MOD | `app/src/preferences/pages.rs:476` | `Ctrl` | `Command` on macOS |
| COPY-0007 | MOD | `app/src/preferences/pages.rs:478` | `Alt` | `Option` on macOS |
| COPY-0008 | MOD | `app/src/preferences/pages.rs:414` | `Grid 1 (Alt+1)` | `Grid 1` plus the bound key, formatted for the platform |
| COPY-0009 | MOD | `app/src/preferences/pages.rs:415` | `Grid 2 (Alt+2)` | `Grid 2` plus the bound key, formatted for the platform |
| COPY-0010 | MOD | `app/src/preferences/pages.rs:490` | `Grid 1 (Alt+1)` | `Grid 1` plus the bound key, formatted for the platform |
| COPY-0011 | MOD | `app/src/preferences/pages.rs:491` | `Grid 2 (Alt+2)` | `Grid 2` plus the bound key, formatted for the platform |
| COPY-0012 | MOD | `app/src/preferences/pages.rs:510` | `Grid 1 (Alt+1)` | `Grid 1` plus the bound key, formatted for the platform |
| COPY-0013 | MOD | `app/src/preferences/pages.rs:511` | `Grid 2 (Alt+2)` | `Grid 2` plus the bound key, formatted for the platform |
| COPY-0014 | MOD | `app/src/preferences/pages.rs:528` | `Grid 1 (Alt+1)` | `Grid 1` plus the bound key, formatted for the platform |
| COPY-0015 | MOD | `app/src/preferences/pages.rs:529` | `Grid 2 (Alt+2)` | `Grid 2` plus the bound key, formatted for the platform |
| COPY-0016 | MOD | `app/src/preferences/pages.rs:537` | `Grid 1 (Alt+1)` | `Grid 1` plus the bound key, formatted for the platform |
| COPY-0017 | MOD | `app/src/preferences/pages.rs:538` | `Grid 2 (Alt+2)` | `Grid 2` plus the bound key, formatted for the platform |
| COPY-0018 | MOD | `app/src/shell/hud.rs:61` | `Alt` | Platform keycap text (`Option` on macOS) |
| COPY-0019 | MOD | `app/src/shell/keymap/editor.rs:151` | `'{name}' is a reserved hotkey in KiCad and cannot be assigned.` with name from `RESERVED` at editor.rs:37 (`… | Format the reserved names through the platform modifier mapping |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `preferences-mouse` | C | 18 | Set pan, zoom and drag gestures | U1a, U2c, U2f, U4l |
| `table-properties` | C | 45 | edit cell contents and borders | U1a, U1e |

## How the code works today

- The keycap renderer `shell/chrome.rs:74 keycaps(c, caps, ink, fill)` is correct; text paths bypass it with literals (the audit's UIT-45: preferences mouse page, table dialog strings, `shell/palette/hotkeys.rs`).
- W1B adds `mod_name()` ("Cmd" / "Ctrl") and `alt_name()` ("Option" / "Alt") next to `KeyPlatform` in `keymap.rs` (W1B step 7); T2b converts the hotkey editor's display to the chord formatter (T2b step 6). This package takes the rows they do not: it must not start before both are merged.

## Work, in order

1. Rows COPY-0001 to COPY-0019 (table below): replace each literal with the function's output (`format!("{}+Z", mod_name())` for fixed chords, the keycap element where the string is a hint on a button, `mod_name()`/`alt_name()` for the modifier pickers).
2. Rows COPY-0008 to COPY-0017: drop the "(Alt+n)" suffix from the label; the hotkey row already has a keys column.
3. UIT-45 text paths: the table-properties syntax help, the jobset help and the `preferences` mouse page: replace modifier words by the same calls.
4. Add the budget `modifier_words` to `xtask/src/theme_scan.rs`: a string literal in `crates/app/src` containing `Ctrl`, `Alt+`, `Cmd` or `Option` outside the keymap tables and test files; today's count, shrink only.

## Proof

- Pictures: `hotkeys`, `hotkeys-changed`, `hotkeys-conflict`, `kicad-keys`, `preferences-mouse`, `table-properties`, `symbol-context-menu`, `inspect-track`, `manager-jobset`: no word "Ctrl", "Alt" or "Command" in a hint; keycaps in the platform's glyphs.
- The key words follow the machine that renders: the reviewer opens `preferences-mouse` and `hotkeys` rendered on the Mac (Cmd, Option) and, if the PC is available, on the PC (Ctrl, Alt); the report names the machine of each picture.
- `cargo xtask theme-check`: `modifier_words` lower than at the start by the row count.
- Judged against `docs/design-bar.md` section 8 (U0f) where a picture shows the words: the orchestrator opens the scenes listed above; target A.

## Out of scope

- Remapping keys that macOS reserves: W1B. The key table and the "Differs from KiCad" list: T2b.

## Owner decisions

_None._

## Dropped

_None._
