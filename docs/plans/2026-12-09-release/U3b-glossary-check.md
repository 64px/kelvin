# U3b The glossary is a check: `cargo xtask words`

| | |
| --- | --- |
| Track | Screens |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group U-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5 (it writes a scanner; the allow list it starts from is generated and shrinks). The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group U-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 450 changed lines (scanner 300, starting allow list generated, tests 100, glossary additions 50) |
| Depends on | U3a, U3d, U0f |
| Blocks | none |
| Owns | `xtask/src/words.rs` (new), `xtask/src/main.rs` (one dispatch line next to `["theme-check"]` at line 265), `xtask/checks/words.txt` (new, shrink-only), `docs/polish/glossary.md` (rows added by this package only) |
| Shares | `xtask/src/main.rs` with every package that adds a check (one line each). `docs/polish/glossary.md` with U3c (term rows for display names). |

## Outcome

- `cargo xtask words` fails the merge gate when a user-facing string literal in `crates/app/src` breaks a rule of `docs/polish/glossary.md` that a program can decide: a banned form from the Terms table's "Not" column (Output directory, F.SilkS, -- Already Placed --), three full stops for an ellipsis, "Please ", "Error!", British spellings from a short list (colour, centre, behaviour, neighbour, grey as a label), an engine command id (`word.word` of a registered command) or a UUID shown as text, `{slash}` in a displayed name, modifier words (U3d's budget moves here).
- The check starts from a generated allow list of the strings that fail today (so it is green on the day it lands) and the list only shrinks, like the other four checks.

## Findings covered

| Id | Sev | Finding | Scene anchor | Theme |
| --- | --- | --- | --- | --- |
| UI-b3-59 | S3 | Shortcut glyphs and case are inconsistent across screens | `scene_table.rs:1084` `symbol-context-menu` | UIT-45 |

## How the code works today

- Check conventions. Each check is `xtask/src/<name>.rs` with `pub fn run(args: &[&str]) -> ExitCode`, dispatched in `xtask/src/main.rs` (line 260-265: `["test-bar"]`, `["file-size"]`, `["swallow"]`, `["dup-fn"]`, `["theme-check"]`); the allow lists are `xtask/checks/*.txt` (dead-pub, dup-fn, file-size, swallow, test-bar), one entry per line, shrink-only. `xtask/src/file_size.rs` is 132 lines and shows the pattern: `git ls-files`, evaluate, print problems and a count, exit code.
- The glossary. `docs/polish/glossary.md` (44 lines, by agent PB, 2026-12-01): a Rules table, a Terms table with a "Not" column, and a list of things "Left as KiCad has it, on purpose". `shell/words.rs` already applies part of it at run time (`is_uuid` line 173, `is_engine_name` line 177, `clean`, `io_reason`). Nothing checks the source literals.
- What is a user-facing literal. No type marks it. The scanner takes the literals that are the first or second argument of `text(`, `button(`, `Button::new(`, `.label(`, `.help(`, `.title(`, `.caption(`, `toast(`, `Dialog::new(` and `format!` inside those, and the right side of `("..", "..")` pairs in files named `view.rs`, `form*.rs`, `pages.rs`. A literal that no rule matches is not reported, so the false-positive risk is only in the banned forms.

## Work, in order

1. `words.rs`: read the Terms table of the glossary; the "Not" cells that are plain phrases (no parentheses, no `for the document`) become banned forms. Add the fixed list of the Rules table (ellipsis, `Please `, `Error!`, British spellings, `{slash}`, modifier words). Add the id check: a literal with `[a-z]+_[a-z_]+` or `[a-z]+\.[a-z_]+\.` or a UUID in a position of the list above.
2. Output: `file:line: <rule>: "<literal>"`, then `words: N problems`; with the allow list: an entry is `file|rule|literal`; an entry that no longer matches is itself a problem (the list must shrink, as in `swallow.txt`).
3. Generate `xtask/checks/words.txt` from the tree at the commit (after U3a and U3d are merged it holds the strings that U3a did not cover: the sweep did not read every body, `copy-sweep.md` "Not covered").
4. Dispatch: one line in `main.rs`; add the check to the merge-gate list where `theme-check` is listed (the executor greps `docs/briefs/lanes.md` and the gate script).
5. Glossary additions. The terms that U3a's replacements and U3c's display names introduce (Local label, Global label, Hierarchical label, Netclass flag, Open in Finder / Open in File Explorer, Capture failed) are added to the Terms table in the same commit as the scanner, so the check and the table agree.
6. UI-b3-59 ("shortcut glyphs and case are inconsistent across screens") is this package's: Title Case for headings, sentence case for labels, one numeric format (U2f), one term ("Solder mask"). The glossary rows say which; the scanner enforces what a program can.

## Proof

- Tests (two, both pin a contract): a fixture file with one literal per rule fails with exactly that rule; a fixture whose allow entry no longer matches fails. Mutation: remove the `...` rule; the first fixture fails.
- `cargo xtask words` prints `words: 0 problems` on the tree, and the allow list line count (the number goes in the report). The merge-gate list includes it.
- The reviewer introduces `"Output directory"` in a throwaway branch and sees the check fail with file and line.

## Out of scope

- Rewriting the strings: U3a, U3e, U3c.
- Checking sentence endings and tone (not decidable by a program).
- Translations: the interface is English only in this release.

## Owner decisions

2. Sentence case (the owner's bar, U0f) and the glossary's Title Case for KiCad's menu items, buttons and dialog titles: no conflict is created by this plan. The approved mockup mixes them the same way ("Search or run a command", "Run DRC", "Layer Presets"): Kelvin's own sentences are sentence case, KiCad's own names keep KiCad's capitals (glossary Rules). The scanner enforces the glossary as written. Recommendation: keep.

## Dropped

_None._
