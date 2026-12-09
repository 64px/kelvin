# C0 Convenience: the cut for the first release

Track "Convenience: the work the software takes over". Source: `docs/audit/2026-12-09/friction-research.md` (63 chores, `FRIC-01` to `FRIC-63`). Written 2026-12-09 against branch `v02`. The packages are `C1` to `C6`; this file is the decision and the account of every chore.

## The rule behind the cut

The first release takes a chore when it changes a default or adds one action on code that exists, the engineer meets it on every board, and it needs no new reader per file format and no new network use. A chore that needs one of those is Later unless it is small. Everything below is read against the live tree, not the report's "Kelvin today" lines.

Every automation in the packages takes one of four forms, and each package says which for each chore:

| Form | Meaning | Used for |
| --- | --- | --- |
| A | The default is already right: no step at all | house profile, grouping of the BOM, the order file, fab rules on a new board, the remembered house |
| B | Done, with a one-line notice and one undo step | fab rules on a new project, a footprint default after the user accepted it |
| C | Offered as a one-key suggestion, listed before it applies | PWR_FLAG, tidy silkscreen, "Use fab rules" on an open board, "Use it" for a footprint default, copy setup |
| D | Run as a check: a row, never a block, never a change | stale DRC notice, rotation to check, mask web, drill count, advice rows |

Section 7 of the report is applied as a hard rule in every package: show the change before making it (or list it first), one undo step, never move or alter what the user placed by hand, never silently. Where a package touches something the user placed (a silkscreen label, a rule value), the rule is a test in that package, written so it fails when the rule breaks.

## The first release: six packages

| Package | Title | Chores | Executor | Size | Forms |
| --- | --- | --- | --- | --- | --- |
| C1 | Fab hand-off: BOM that an assembler can read, rotations to check, order file | FRIC-01 (JLCPCB done, PCBWay read once), 03, 08, 19, 22; 35 and 54 confirmed done | Ember 1.1 | M | A, D |
| C2 | The board starts right | FRIC-04, 25; the write half of 37; the remembered house of 03 | Sonnet 5.5 | L | B, C, A |
| C3 | Checks that stay current | FRIC-02, 18, 37 (the row); 17 confirmed done | Sonnet 5.5 | M | D |
| C4 | Schematic chores | FRIC-13, 11 | Ember 1.1 | M | C, then A |
| C5 | Tidy silkscreen | FRIC-07 | Sonnet 5.5 | M | C |
| C6 | Advice rows nobody runs | FRIC-28 (balance and aspect), section 4 rows 11 and 52 | Ember 1.1 | M | D |

Order between packages (they share files): A3e, then C1, then C3, then C6 (all three touch the fab sheet and `bundle.rs`); C3 before C2 (the `mask_web` limit); C4 before C5 (both add a row in the marker menu); W3C and W3B before C3, C4 and C5 (the Checks panel). C1, C2 and C4 can otherwise run in parallel. Sonnet is the executor where the package changes when checks say something (C3), creates or writes project settings (C2) or places geometry under a "never move what was placed" rule (C5); the other three are Ember with the text, thresholds and tests spelled out.

### What the first release gives a hardware engineer, in the order they meet it

1. New project: the fab's rules and stackup are already in Board Setup (C2).
2. Schematic: the power-flag error clears with one click; the footprint of a generic part is already filled after the first time (C4).
3. Layout: reference labels off pads in one action, one undo (C5).
4. Before the files go out: a notice when DRC is stale, and rows for mask web, drill holes, reference text, vias in pads, copper balance, rotation to check (C3, C6, C1).
5. Order: the BOM does not merge unlike parts; the order form's options are in a text file to paste (C1); the fab choice is remembered (C2).

## Challenging section 2's order

Section 2 lists twenty in the order of value for effort. This is where the cut differs and why.

| Report # | Chore | Decision | Reason |
| --- | --- | --- | --- |
| 1 | FRIC-01 column profiles | First release, smaller than written | JLCPCB columns are done and correct. PCBWay and OSH Park get a generic BOM and KiCad's own position columns (`assembly.rs:368` `generic`), not a PCBWay template; C1 reads PCBWay's page once and uses it or says it did not check. AISLER needs its limits and its BOM columns, neither of which the report read. A profile learned from a sample CSV is a new reader of arbitrary files: Later. |
| 2 | FRIC-02 gate before every export | First release as an after-the-fact notice | The fab bundle already gates. For the other exports a quiet notice and a stale marker cost one stamp and one toast. Running the checks first costs seconds on a big board and the report's own sources ask for a quiet check; Later. |
| 3 | FRIC-04 fab rules at board creation | First release | `house_rules::rules_text` and the setup commands already exist; nothing calls them from creation. |
| 4 | FRIC-13 PWR_FLAG | First release | The one error every board has; a Kelvin addition to the marker menu. |
| 5 | FRIC-07 tidy silkscreen | First release | An hour per board and no tool anywhere. The one new algorithm in the cut, therefore a Sonnet package. |
| 6 | FRIC-05 numbers for BOM lines | Later | It sends the board's values and footprints to JLCPCB's search for every unnumbered line (the existing fetcher, a new use of design data) and has to pick a part that the designer signs. Offered, button-triggered, one package of its own after the first release. |
| 7 | FRIC-08 rotation | First release as rows, not as a render | The table and the per-part field `ft_rotation_offset` exist. The missing step is telling the user which parts the table never saw. The pin-1 render of the CPL is Later. |
| 8 | FRIC-06 Update PCB preview | Later | KiCad's dialog already previews the changes before it applies them; per-line decline would change a ported dialog, which needs a ruling under rule 37 of `docs/briefs/lanes.md`. |
| 9 | FRIC-12 fill MPN, description | Later | Follows 05 and uses the same record fetch. |
| 10 | FRIC-11 footprint defaults | First release | Small, acts only at placement, offered once. |
| 11 | FRIC-37 mask minimum | First release, gated on a source | The row and the setting need the house's published figure; C3 reads it from the page or ships neither. |
| 12 | FRIC-22 unambiguous BOM | First release | Fixes a real merge bug (KiCad issue 15255) in the grouping key. |
| 13 | FRIC-19 order sheet | First release as text | A text file to paste; a copy button per field needs a UI the plugin result lacks. |
| 14 | FRIC-47 revision, date, commit | Later, with the release action | `${REVISION}` and `${ISSUE_DATE}` already resolve on the board and the schematic (`drawing_sheet/title_block.rs:114-130`). Only `${COMMIT}` and the stamping are missing, and they belong to the release action. |
| 15 | FRIC-25 carry setup | First release, in C2 | Net classes, text variables, constraints, view presets and the rules file all live in the `.kicad_pro` and the `.kicad_dru`; copying those is one command. |
| 16 | FRIC-14 release action | Later | Composes the pieces that C1, C3 and C6 make; builds after they land. |
| 17 | FRIC-30 test points | Later | A heuristic over net names; the review module's name table needs an owner decision on which nets matter. |
| 18 | FRIC-28 acid traps, balance, aspect | First release for balance and aspect; acid traps Later | Pour angles need geometry that KiCad's `copper_sliver` partly covers; balance and aspect are plain. |
| 19 | FRIC-16 widths from current | Later | KiCad's net class has no current field; a project key and a finding type are a model change. |
| 20 | FRIC-10 one-step part | Later | A reader per format (SnapMagic, Ultra Librarian, manufacturer ZIP). LCSC is done (`kelvin lib import`). |

Promoted from outside the twenty: FRIC-18 (drill count against the board, cheap, in C3), FRIC-11 and FRIC-25 are in the twenty, and two rows from section 4 (reference text on silkscreen, via in pad) because they cost a function each and nobody has them.

## Every chore, in one table

Key: C1 to C6 package; L = Later; N = Not building; D = already done in the live tree; E = owned by another package.

| Id | Where | One line |
| --- | --- | --- |
| FRIC-01 | C1 (+L) | Fixed per-house profiles in C1; learned-from-sample EMS profile and AISLER are Later |
| FRIC-02 | C3 | Stale marker and notice after export |
| FRIC-03 | C1, C2 | File set exists; remembered house in C2; a menu entry for it would be the menu package's (W1B) |
| FRIC-04 | C2 | Rules and stackup at creation |
| FRIC-05 | L | Numbers for BOM lines (offered, network use) |
| FRIC-06 | L | Per-line decline in Update PCB needs a ruling |
| FRIC-07 | C5 | Tidy silkscreen |
| FRIC-08 | C1 | Rotation rows |
| FRIC-09 | L | Footprint against datasheet: agent, L size |
| FRIC-10 | L | One-step part from ZIP or URL |
| FRIC-11 | C4 | Footprint default per symbol |
| FRIC-12 | L | Fill MPN, manufacturer, description |
| FRIC-13 | C4 | PWR_FLAG marker action |
| FRIC-14 | L | Release action |
| FRIC-15 | N | Rough place by sheet |
| FRIC-16 | L | Widths from current |
| FRIC-17 | D | Exclusion by rule, comment and multi-select exist in the marker menu (`checks/edit.rs:146`) |
| FRIC-18 | C3 (+C6) | Drill count in C3; reference text in C6 |
| FRIC-19 | C1 | Order text file |
| FRIC-20 | L | Datasheet design review: agent |
| FRIC-21 | L | Drop a datasheet PDF into a draft part (the CLI `kelvin lib create-part` exists; the app drop is Later) |
| FRIC-22 | C1 | Unambiguous BOM |
| FRIC-23 | D | Built-in plugins answer it; no work |
| FRIC-24 | L | Diff exists (`kelvin pcb diff`); attaching it to a release is Later |
| FRIC-25 | C2 | Copy setup |
| FRIC-26 | L | Design block label auto-increment |
| FRIC-27 | L | BOM cost and swap |
| FRIC-28 | C6 | Balance and aspect; acid traps Later |
| FRIC-29 | L | Net rename everywhere; verified: no net rename command (`rg "name: \"(net|label)\." crates/engine/src/core` finds only `label.add`, `label.convert`) |
| FRIC-30 | L | Test point check |
| FRIC-31 | L | Impedance mismatch notice and JLCPCB workbook |
| FRIC-32 | L | Pull in a decoupling capacitor |
| FRIC-33 | L | Compare parts: agent |
| FRIC-34 | E | The key preset is O1 and T2a (VET-01); the settings import is the start wizard, not this track |
| FRIC-35 | D | `assembly_checks` fails on unannotated, UTF-8 written; jump to the part is Later |
| FRIC-36 | L | Ground via check, with 30 |
| FRIC-37 | C3 (+C2) | Mask web row; the setting is written by C2 |
| FRIC-38 | D | `kelvin pcb models --fetch`, stand-in bodies; fetch on open is a setting choice, not built here |
| FRIC-39 | D | Panelizer exists (`fab/panel/`) |
| FRIC-40 | L | Self-contained project check |
| FRIC-41 | L | Docs recipe, with 14 |
| FRIC-42 | L | Hierarchical label to sheet pin default |
| FRIC-43 | D | `kelvin pcb ibom` exists; belongs in the release recipe (Later) |
| FRIC-44 | L | Recipe library, with 14 |
| FRIC-45 | L | Board frame helper (the agent has `setOutline` in A3a) |
| FRIC-46 | D | Review check `thermal` exists |
| FRIC-47 | L | `${COMMIT}` and stamping, with 14; `${REVISION}` and `${ISSUE_DATE}` already resolve |
| FRIC-48 | L | Skew matching: router |
| FRIC-49 | L | Differential pair helper |
| FRIC-50 | L | Swap footprint with pad matching |
| FRIC-51 | D | Repeat layout exists (`board.repeat_layout`); the stale-copies item is Later |
| FRIC-52 | L | Per-variant bundles; `jlc()` already honours the current variant (`assembly.rs:191`); iteration over variants is not done |
| FRIC-53 | D | `kelvin pcb stitch` and `board.stitch_vias` exist |
| FRIC-54 | D | One DNP switch drives both files (`assembly.rs:281` `select`) |
| FRIC-55 | L | Fab notes block |
| FRIC-56 | N | Sheet renumbering |
| FRIC-57 | D | `vcs/init.rs`, local history, `.gitignore` template exist |
| FRIC-58 | N | Teardrops on by default |
| FRIC-59 | L | Snap after import |
| FRIC-60 | N | Mated connector check |
| FRIC-61 | N | BGA fanout |
| FRIC-62 | N | Multi-board system file |
| FRIC-63 | N | Bring-up sheet |

### Later: the mechanism and the order I would build them in

| Order | Chores | Package sketch (to write after the first release) | Size | Doer | Why it waits |
| --- | --- | --- | --- | --- | --- |
| 1 | 29 | `net.rename` in the engine plus an app row: rename the net on every sheet, list what it touches first | M | deterministic | New engine command; local labels and global labels differ per sheet |
| 2 | 14, 41, 43, 44, 24, 47 | `release.cut`: runs the gate, the fab bundle for the remembered house, the schematic PDF, two renders, the IBOM, the diff since the last tag, stamps `${COMMIT}`, commits and tags; never pushes, never overwrites a tag | M | deterministic | Composes C1, C3, C6 |
| 3 | 05, 12, 27 | In the Assembly view (`app/src/shell/plugins/assembly.rs`) a button "Find LCSC numbers" that shows what will be sent and then fills a field, one undo | M | both: matching passives is deterministic; the agent chooses among ICs with `kelvin.lib.find` and the stock record | New use of design data on an existing fetcher; needs the consent wording |
| 4 | 16, 30, 36, 32 | A review-module step: net class current field (a project key), finding types for width, test point, ground via, decoupling pull-in as an offered move | M each | deterministic | Needs the owner's choice of which nets count as rails and probe nets |
| 5 | 06 | Per-line decline in Update PCB | M | deterministic | Ruling under rule 37 |
| 6 | 10, 21 | Drop target for a ZIP, folder, MPN or datasheet PDF; a format detector, then `parts::import` | L | both | A reader per format |
| 7 | 31, 55, 59, 52, 40, 42, 45, 26, 49, 50 | Small follow-ups, each S to M | S to M | deterministic | Each is one action on code that exists; none changes what a first board looks like |
| 8 | 09, 20, 33 | Datasheet audit and design review: findings that cite page, pin and net; Kelvin verifies the net facts and drops the rest | L | agent with deterministic receipts | Needs a verb that reads a datasheet page (A3 has none: see below) |
| 9 | 48 | Skew matching as a rule outcome | L | deterministic | Router work for the Neon lane |

### Not building

| Id | Reason |
| --- | --- |
| FRIC-15 rough place by sheet | L size; moves every part on the board, which is the thing the owner and the report's own sources say automation must not do; the evidence is titles only; the old autoplacer stays |
| FRIC-56 sheet renumbering | rare (a revision that adds a sheet); the page-number command exists |
| FRIC-58 teardrops by default | opinion about the user's copper; the setting exists and `teardrops.set` is the answer; Section 7 rule 3 |
| FRIC-60 mated connector check | needs a multi-board file that does not exist |
| FRIC-61 BGA fanout | L, router work, few boards; its fab-rule half is C2 |
| FRIC-62 multi-board system | new file format and a second document model; niche against the cost |
| FRIC-63 bring-up sheet | the report says its own evidence is thin |

## Corrections to the report (found in the live tree)

1. "Does it for JLCPCB, PCBWay and OSH Park" (FRIC-01, 03): column names and rotation fixes exist only for JLCPCB. PCBWay and OSH Park get a generic BOM and KiCad's position file (`crates/engine/src/fab/assembly.rs:368` `generic`). OSH Park does not assemble.
2. "No AISLER preset" is right, and a preset cannot be added from what the report read: the `Limits` table needs AISLER's published limits and its BOM columns.
3. FRIC-02: the Plot and drill dialogs' `check_zones` defaults are `false` (`app/src/shell/plot_board.rs:60`, `board_files.rs:87`), confirmed. The gate in the bundle is real (`fab/bundle.rs:103`, `checks.rs:235`). The report left open "what KiCad does at plot time": the job parameter defaults to false; the GUI plot dialog's tick is a remembered setting.
4. KiCad 10.0.8 has no ERC or DRC "fix actions" in its source; the report's forum quote describes a later branch. Kelvin's marker actions (C4, C5) are additions in Kelvin's own panel.
5. FRIC-17: the marker menu already has exclude by rule, exclude with comment and multi-select exclude (`checks/edit.rs:146`). The report's "grouping and bulk exclude were not traced" is answered: bulk exclude exists; grouping the list by rule is W3B.
6. FRIC-47: `${REVISION}` and `${ISSUE_DATE}` already resolve in board and schematic text (KiCad's title block variables, `drawing_sheet/title_block.rs:114-130`). The report wrote that the three variables are missing; only `${COMMIT}` is.
7. FRIC-04: `house_rules::rules_text` already builds the house rules as `.kicad_dru` text; the report did not say so. That is what makes C2 a composition and not a new table.
8. FRIC-05, 08, 27: the "BOM drawer" the report names does not exist. The line view is the Assembly view (`app/src/shell/plugins/assembly.rs`, fed by `fab::ibom::lines`).
9. FRIC-03: the fab bundle is reached in the app only as a built-in plugin in the palette (`crates/plugins/builtin/fab-bundle/kelvin-plugin.toml`, `mounts = ["palette", "panel", "mcp"]`); there is no menu entry. A menu entry would be W1B's work.
10. FRIC-29: confirmed there is no net rename command; FRIC-52: the bundle uses `board.current_variant` (`assembly.rs:191`) but does not iterate variants.

## Who does it: code or agent, and the verbs

Every chore in the first release is deterministic code. None needs an agent's judgement.

How an agent reaches them, with no new always-on text (A5 holds the 4,600-byte cap; `search` finds the descriptions, A3c):

| Chore | Agent call | Where it comes from |
| --- | --- | --- |
| C1, C3, C6 rows | `kelvin.fab({house, folder})` or `kelvin.export.fab` returns Warn and Fail rows in `problems`, plus the new `order` file | A3e (`kelvin.fab`) |
| C2 | `kelvin.apply('fab.apply_house', {stackup})` lists; `{stackup, apply: true, mode: "new"}` applies. `kelvin.apply('project.copy_setup', {from})` | the generic `kelvin.apply` (A3a, A3b); the new commands only need a good description and a title |
| C4 | `kelvin.apply('symbol.add_power_flag', {document, at})`; `symbol.set_footprint_defaults` | same |
| C5 | `kelvin.apply('board.tidy_silkscreen', {apply: false})` first, then `{apply: true}` | same |

Agent doers in the Later table and the verb each needs:

| Chore | Verb | State |
| --- | --- | --- |
| 05, 12, 27 | `kelvin.lib.find` and `kelvin.lib.pick` choose a library part; a stock and price read of an LCSC number is `part.search` (unchanged by A3c) | exists |
| 10 | `part.import` | exists for LCSC; format detection is new |
| 09, 20, 33 | read one page of a datasheet PDF as text and as a picture | not in A3a to A3f; `parts/datasheet` reads PDFs inside the engine but no verb exposes a page. Writer A should add one read verb or these three stay out of reach |
| 30, 36 | `kelvin.find` of pins and nets (A3c) is enough for the candidate nets | planned |

## Owner decisions

1. Tick "Check zone fills before plotting" by default in the app's Plot, Gerber and Drill dialogs (C3). Recommendation: yes, with a deviations entry: a plot with stale zones loses copper. Default: leave it off and show only the notice.
2. Does KiCad 10 keep a `kelvin` key in a `.kicad_pro` it saves (C2)? The owner opens one project once. Default: ship.
3. The first-run fab default is JLCPCB 2 layer (C2). Default: that.
4. PCBWay template columns (C1) and the figures for mask web and via aspect ratio (C3, C6): the executors read each house's own page and ship a row only with a source. Default: no figure, no row.
5. AISLER: add it after someone reads its limits and its BOM columns. Default: Later.

## Surprises in the code

- The fab bundle is the one export that gates itself, and it is reachable only through a palette plugin; the ordinary Plot and Gerber dialogs in the app and the jobsets carry no gate and default the zone refill off.
- `house_rules.rs` already holds everything FRIC-04 needs (the house limits and the rules text); the missing piece is a caller at project creation.
- The assembly line view exists in the app and has LCSC and MPN search, but it is not the BOM that the fab bundle writes: two groupings of the same board (`fab::ibom::lines` and `fab::assembly::jlc`). C1 changes only the second.
- There is no per-project place for a Kelvin setting. C2 and C4 use one root key `kelvin` in the `.kicad_pro`; if KiCad drops it on save, the settings are lost, which is a reason to ask the owner to check once.
- `board_item.offset` is the move command for board items and it refuses a locked one; C5's rule "never move a locked label" is therefore also the engine's rule.

## What I did not verify

I read code and ran no build, test or tool, as the brief says. Not checked: the JLCPCB, PCBWay, OSH Park and AISLER pages (no network use); how the app stores user settings and how the toast action is wired; the names of several engine helpers that the steps name with an `rg` hint; the Excellon reader's output shape for the drill count; that the demo boards named in the proofs have the faults the proofs need.
