# A6e Rename a net everywhere: `net.rename`

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: the rule for which items carry a net's name, and what a rename does when the new name already exists, are design decisions in the engine. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 650 changed lines (about 300 code, 350 tests and fixtures) |
| Depends on | A2b (net names without the `{slash}` escape in replies and queries), A3f (`left_undone` convention for the reply) |
| Blocks | A9d (a change request in the `change` family), the "later" item 1 of C0 (the app row for the same command) |
| Owns | `crates/engine/src/core/sch_net_rename.rs` (new), `crates/engine/src/core/mod.rs` (one `mod` line), `crates/engine/src/core/commands.rs` (one registration), `crates/engine/src/ax/recipes.tsv` (one row) |
| Shares | `commands.rs` with every package that adds a command (one line each, merge by hand) |

## Outcome

- `net.rename {from: "SDA", to: "I2C_SDA"}` renames the net on every sheet where it has a name carrier, in one undo step, and says which items changed: sheet, kind and position of each label, power symbol or sheet pin.
- A rename onto a name that another net already has is refused with both nets' pads counted, unless `merge: true`, which joins them and says so in the reply.
- `preview` shows the list and changes nothing. The board is not touched; the reply's `next` is `board.update_from_schematic`.
- A change request after a design ("call it I2C_SDA") is one call instead of a search over label items.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-05 | S2 | No command renames a net on every sheet; `label.add` and `label.convert` are the only label commands; C0 lists FRIC-29 as "Later: new engine command" | `crates/engine/src/core/sch_create.rs:132` (`label.add`), `crates/engine/src/core/sch_label.rs:29` (`label.convert`); `C0-convenience-cut.md` row FRIC-29 |

## How the code works today

- Net names in the schematic come from items that carry one: local, global and hierarchical labels, power symbols (the value of a power-flag symbol such as `+3V3`), sheet pins and, for buses, bus labels and aliases. KiCad computes the name of a connected group in `ConnectionGraph` (`crates/engine/src/sch/connectivity/graph.rs:89`): `recalculate` (`:121`), `subgraph_for_item` (`:185`), `connected_items` (`:276`), `subgraph_net_name(sg)` (`:785`). The name of a local label is prefixed by its sheet path (`/SHEET/NAME`), a global label is not, and a hierarchical label connects to the sheet pin of the same name.
- Label text is changed today only through `item.set {id, property: "Text"}` on one label, which renames one label and can split the net (the two ends then have different names): that is the failure `net.rename` removes. Whether `item.set` can set a power symbol's value is not verified (`field.set {id, field: "Value"}` does: `do_tool.rs:23` text).
- Commands are registered in `crates/engine/src/core/commands.rs:33` (`COMMANDS`) with `CommandDef { name, title, description, args, effects, run }`; `sch_label.rs:29` is a small example. A command works on a `Commit` (`pcb_create.rs:137` shows the shape) and every command in a call is one undo step.
- Kelvin-only commands that have no KiCad source (for example `board.place_footprint`) follow the convention of `docs/deviations.md`: a command that adds behaviour and changes no KiCad result is not a deviation. The executor reads `docs/deviations.md` section 1 and writes "no deviation" in the progress file, or the entry if the orchestrator's rule 37 says otherwise.

## Work, in order

1. **Find the carriers.** For net `from` (a name as `find {kind: "net"}` prints it, A2b's unescaped form), build the `ConnectionGraph` for the whole hierarchy, find every subgraph whose `subgraph_net_name` equals `from`, and collect its name-carrying items: labels of all kinds, power symbols, sheet pins and hierarchical labels. The rule of the item set: a label or pin that is the *driver* of the name (the item that gave the name) and every other label in that subgraph that carries the same text. Items that carry a different text in the same subgraph (two names on one net) are listed in `warnings` and left alone; a net with two names is a design question, not a rename.
2. **The rename.** Set the text of each carrier to `to`: for a local label keep the sheet-local meaning (the new text without the sheet prefix: the prefix is derived); for a global label the text; for a power symbol the `Value` field (only when it is a power symbol, not a power flag with a fixed library value: when the symbol's library value is fixed, list it under `left_undone` with the reason "its name is the library's"); for a sheet pin and its hierarchical label in the child sheet, both ends together, so the pair stays connected. Use the engine's own item edit path (the one `item.set` and `field.set` use), not a text replacement in the file.
3. **Collision.** After step 1, check whether `to` names another net (a subgraph name equal to `to`, local names compared with their sheet prefix). If yes and `merge` is not true, refuse with `net X exists with N pads; rename would join it with Y (M pads)`, and the hint `pass merge: true to join them, or pick another name`. With `merge: true` do the rename and put `joined: {with: X, pads: n}` in the reply. Names that differ only by case are different nets (KiCad is case-sensitive); say so in the refusal for a near-equal name.
4. **Reply.** `{from, to, changed: [{sheet, kind, at: [x, y] mm, id}], warnings, left_undone, joined?}`, at most 40 changed rows then `more: n`. `next`: `board.update_from_schematic` when the design has a board. With `preview` the same reply, nothing changed.
5. **Registration and recipe.** Register in `commands.rs`; the arguments are `from` (text, required), `to` (text, required), `merge` (bool, default false). One row in `recipes.tsv`: "rename a net".

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-05 | `search "rename net"` finds no command; renaming through `item.set` on one label of a two-sheet net leaves two net names (ERC `label_dangling`, or a split net in the netlist) | `net.rename` on the same fixture gives one net name in the netlist on both sheets |

Fixture: a small hand-written two-sheet project in the test (a root sheet and one child sheet, a global label, a local label, a hierarchical pair, a `+3V3` power symbol); the corpus has real ones (`D:/kelvin/ref/kicad/demos`, hierarchical demos) for the by-eye run.

- `a_net_has_one_name_on_every_sheet_after_a_rename` (checks logic against the netlist of the fixture, not against the command's own list): the netlist written by `schematic.kicad_netlist` before has net `SDA` on both sheets; after, `I2C_SDA` on both and none left named `SDA`. Break: skip hierarchical labels; the child sheet keeps the old name.
- `a_rename_onto_an_existing_net_is_refused_and_merge_joins_them` (pins the decision of step 3). Break: ignore the collision check; the refusal test fails.
- `a_power_symbol_with_a_fixed_library_value_is_left_and_listed` (pins `left_undone`). Break: rename it anyway.
- `a_rename_is_one_undo_step_and_preview_changes_nothing` (guards a contract of every command). Break: apply the preview.

Gate: `cargo xtask roundtrip` is untouched (no writer change). By eye: run the command on one hierarchical demo copy and read the netlist with `schematic.kicad_netlist`.

## Out of scope

- Renaming on the board only: net names there come from the schematic by `board.update_from_schematic`.
- Bus members, bus aliases (`bus_aliases.set`): listed in `warnings` when a bus carries the net; not renamed.
- The app row (C0 "Later" 1): a person's rename is another package, which calls this command.

## Owner decisions

None. The rule of step 1 (leave a second name alone and warn) is mine; the alternative is to rename every name in the subgraph, which can hide a design error.

## Dropped

Nothing. Not verified: how `ConnectionGraph` is built for a whole hierarchy from a `Commit` (the pcb side builds from `design()`); the executor reads `graph.rs:121` and the ERC code that calls it (`crates/engine/src/sch/erc/`) first.
