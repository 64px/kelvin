# U4n Plugins, console, remote symbols, database library

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 (opens the before and after picture of every finding) |
| Size | M, about 450 changed lines |
| Depends on | U0e, U1a, U3c, U2g, U0f |
| Blocks | none |
| Owns | `crates/app/src/shell/plugins/` (`panel.rs`, `run.rs`, `assembly.rs`), `shell/console.rs`, `remote_symbols/`, `remote_panel/`, `database_settings/` |
| Shares | `shell/plugins/panel.rs` with U3c (the error card). |

## Outcome

- Every finding in the table below is fixed in the picture, not in the code alone: 4 findings (2 of severity S0 or S1) in the plugin panel, the Python console entry, the remote symbols and the database library settings. The target is grade A (U0a's scale, which now includes the measured bar of U0f) on every screen of this package, not B: the screen sits next to the approved mockup (`docs/design-bar/window-checks.png`) without apology.
- Screens that cannot reach A, and why: none known. The executor writes every screen that stays under A, with the cause (KiCad parity, a machine limit, a missing feature, an owner choice), into `docs/progress/u4n/below-a.md`; the orchestrator decides each.
- Shared parts: the screens use the dock header, the inspector's label and field rows and the list row with one gliding hover (U0f, section 8); where a screen of this package draws its own version, the decision column says to replace it.
- The decisions of the table are the design; where the examiners offered two ways, one is chosen here (the Decision column). Shared causes are not fixed here: the dialog frame is U1a, controls U2, words U3, dark and small U5.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b0-08 | S1 | Plugin errors leak raw paths and overflow the card | `scene_table.rs:31` `plugin-panel-written` | UIT-29 |
| UI-b1-40 | S1 | Python console scene has no console — only an apology toast | `scene_table.rs:575` `python-console` | single |
| UI-b5-57 | S2 | Database Library Settings: connection fields are static text, and the failure is a raw ODBC message | `scene_table.rs:1938` `database-settings` | UIT-29 |
| UI-b6-10 | S2 | Remote symbols dialog: two providers expanded at once, status text right-aligned far from its row | `scene_table.rs:1980` `remote-symbols` | single |

### Decision per finding

| Id | Sev | Decision (the one design to build) | Size |
| --- | --- | --- | --- |
| UI-b0-08 | S1 | Wrap errors to the card width; show a friendly title ("Could not write the panel files"), the folder name only (not the full path), the cause in plain words, and one recovery button ("Choose folder…"). S | S |
| UI-b1-40 | S1 | Keep the menu entry (KiCad has it) and ship an honest empty state: "Python scripting is not included in this build", naming the setting or build that enables it. | M |
| UI-b5-57 | S2 | Real fields (Use segmented DSN/Connection string, DSN text, Username, Password masked) bound to the rows; translate ODBC errors to one human sentence naming the DSN plus a "Switch to connection string" recovery; unit for cache size ("256 entries"). | L |
| UI-b6-10 | S2 | Accordion: exactly one provider expanded; status chip directly under the provider name; collapsed rows show name, URL, status chip only. | M |

### Screens this package must lift

| Scene | Grade | Rank in the fifty worst | What the screen is for | Other packages that lift it |
| --- | --- | --- | --- | --- |
| `assembly-dark` | D | 22 | Pick assembly parts | U5 |
| `plugin-fab-written` | D | 28 | Write fab output | U2a |
| `plugin-fab-written-dark` | D | 29 | Write fab output | U5 |
| `plugin-panel-written` | D | 30 | Write panel output | U2a |
| `remote-symbols-invalid` | C | 43 | Fix invalid download settings | U1a, U2g |
| `assembly` | D | - | Pick parts for assembly | - |
| `python-console` | D | - | Open the Python scripting console | - |

## How the code works today

- The plugin panel shows a plugin's run result and errors as raw paths (UI-b0-08); the Python console has no surface (UI-b1-40: `shell/console.rs` with an apology toast); the database settings show connection rows as static text (UI-b5-57).
- The scenes of this package are registered in `shell/scene_table.rs` between lines 31 and 1984 (13 entries).

## Work, in order

1. **Before pictures.** With the scene gate of U0a merged, render the 13 scenes of this package (list under Proof) into `docs/progress/u4n/before/` and keep them; the reviewer compares against these.
2. **Shared parts first.** Check that U1a, and the U2 and U3 packages named under "Depends on", are merged. Findings in the table whose cause is one of them are marked "by U1/U2/U3" in the progress file and are verified, not re-fixed.
3. **Apply the decision table**, severity S0 and S1 first, then S2, then S3. One commit per five findings. For each finding the executor: opens its scene, finds the drawing or view code from the scene function (`scene_table.rs` line in the findings table, then the function it calls), makes the change the Decision column states, re-renders the scene, opens the picture and writes one line in the progress file: finding, commit, "seen: <what the picture shows>".
4. **KiCad first.** Where a decision says to read KiCad (`D:/kelvin/ref/kicad`), the executor reads that source before editing and writes the file and line in the progress file. Where KiCad's behaviour is the reason for the fault, the fault is kept and the finding is written down as "KiCad parity" in the progress file for the owner (no silent skip).

5. **Database settings (UI-b5-57).** Real fields bound to the rows: a segmented DSN / Connection string, DSN text, username, masked password; the ODBC failure through U3c's `explain` (one human sentence, raw text in Details).
6. **Plugin errors (UI-b0-08).** Wrap to the card width; the title "Could not write the panel files"; the folder name only; the cause in plain words; details behind a disclosure.

## Proof

- For each finding the reviewer opens the before and the after picture and ticks the decision in the table. Scenes to re-render and open: `plugin-panel-written`, `plugin-fab-written`, `plugin-fab-written-dark`, `assembly`, `assembly-dark`, `python-console`, `database-settings`, `database-settings-unreachable`, `remote-symbols`, `remote-symbols-empty`, `remote-symbols-invalid`, `remote-symbols-failed`, `remote-symbols-signing-in`.
- Snapshots that the orchestrator judges against the bar (`docs/design-bar.md` section 8): `plugin-panel-written`, `plugin-fab-written`, `plugin-fab-written-dark`, `assembly`, `assembly-dark`, `python-console`, `database-settings`, `database-settings-unreachable`, `remote-symbols`, `remote-symbols-empty`, `remote-symbols-invalid`, `remote-symbols-failed`; each at 1440 by 900 light, at 960 by 640, and dark; target A; the screens that stay below A are listed in `below-a.md` with the cause.
- The screens of the next section are the ones the reviewer judges first; each must reach the grade it names in the progress file (U0a's scale), with the grade of the other packages' work in the same picture counted.
- `cargo check --workspace --all-targets`, `cargo xtask theme-check` and `cargo xtask scenes` (U0a) pass; the numbers go in the report. No new unit test unless a finding is a logic fault (the decision column says so).

## Out of scope

- Progress and Cancel for remote jobs (U2g); the error presenter (U3c).

## Owner decisions

_None._

## Dropped

_None._
