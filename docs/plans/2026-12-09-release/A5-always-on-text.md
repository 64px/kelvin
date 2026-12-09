# A5 The text every agent reads at the start: shorter, true, no benchmark in it

| | |
| --- | --- |
| Track | Agents |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it writes the words and judges them against measured runs. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator (it owns what the product says to agents) |
| Size | M, about 350 changed lines (text 120, tests 80, two measurement runs) |
| Depends on | A1a and A1b (the suite and the arms that measure the text), A2a (`instructions(attached)`, hints), A3a to A3f (the verbs the text names), A4a and A4b (`wait`, `limit`, `job`, `stop`, annotations). Lands last. |
| Blocks | none |
| Owns | `crates/ax/src/do_tool.rs` (`INSTRUCTIONS_*` consts, the length test), `crates/cli/src/surface.rs` (`OPEN`, `DO`, the attached variants), `crates/ax/src/ax/surface.rs` (`render` and `search` descriptions), `crates/cli/src/session.rs:436` (the budget test), `crates/engine/src/ax/recipes.tsv` (rows only, A3c owns the file) |
| Shares | the same files with A2a, A3c, A4b (all earlier) |

## Efficiency ruling of 2026-12-09: no paid agent run in this package

The owner: "after all the changes we run the benchmark once, to not waste my subscription usage". `EXECUTION.md` section 5 wins over every step and proof below that starts a live agent (`claude -p`, `bench-ax`, `bench-agent run` or `suite`, a smoke, daily, weekly or nightly plan, a measurement of one text or surface against another). While the plan is built this package is proven without an agent: tests on fixtures and reference solutions, and a `--dry` mode that stops where the agent would start and prints the command. Every live measurement this package asks for is an arm or a family of the one campaign that runs after the whole plan is merged.

## Outcome

- The always-on text is at most 7,000 bytes (the MCP `instructions` plus `tools/list`), down from the 8,700 that the budget test allows today, and it names every verb the earlier packages add.
- Nothing in it is taken from the benchmark: no part, net or command that one of the 12 tasks uses, and no sentence that exists to make one task pass.
- Every name in it exists on the default surface (a test checks that), and each sentence is kept only if the weekly plan shows it earns its bytes.
- Reference detail that agents rarely need (default fields by kind, query names, the schematic commands, shell recipes) moves behind `search`, which A3c makes answer in under 1.5 KB.

## Findings covered

| Id | Sev | One line | Anchor in the live tree (commit `fbc72a129`) |
| --- | --- | --- | --- |
| Brief item: always-on text | | The audit's token complaint: every session pays for about 8.7 KB before its first call, and the text teaches a task list instead of the product | `crates/ax/src/do_tool.rs:12` (`INSTRUCTIONS`, 4,050 bytes), `crates/cli/src/surface.rs:13` (`OPEN`, 333), `:15` (`DO`, 1,884), `crates/ax/src/ax/surface.rs` (`render`, `search` descriptions), test `crates/cli/src/session.rs:430-445` (caps: `tools/list` 4,600, sum 8,700) |
| BEN-01, BEN-02, BEN-03 (the words half) | S1/S2 | Benchmark-shaped text in `INSTRUCTIONS` and `DO` (A1a replaces the offending strings; this package replaces the whole text so none can return) | `do_tool.rs:18-22`, `surface.rs:15` |

## How the code works today

`INSTRUCTIONS` (`do_tool.rs:12`) is one string constant of 4,050 bytes, passed as the MCP `instructions` (`session.rs:57`, `:164`) and put in the installed skill (`ax/shell.rs:380`, test at `ax/install.rs:531` asserts the skill contains it). A2a splits it into a local start, an attached start and one body. Its blocks: the call shape (two sentences); the code rules (units, names); `READ` (the `find` fields by kind, `drc`/`erc` shapes, `item`, `properties`, `board.outline`, `zonesAt`, four query names with their reply shapes); `EDIT` (a list of 14 commands with their arguments, three of them schematic). The `do` description (`surface.rs:15`, 1,884 bytes) repeats the call shape and ends with export commands and four shell command lines for gerbers, drill, positions and BOM. `OPEN` is 333 bytes; `render` and `search` descriptions are about 200 bytes each. The budget test caps `tools/list` at 4,600 bytes and the sum at 8,700 (`session.rs:436`); `do_tool.rs:444` caps `INSTRUCTIONS` at 4,096 characters because Claude Code cuts server instructions at about that length (the test's own comment; not verified here).

The audit measured (ax-research.md) that the benchmark's tuning shaped this text: `rail_mismatch` and `missing_3d` are tasks 5 and 12; the BOM line is task 7; `U2.14`, `C50` are task 1. Agents on unseen jobs (j1 to j3) did not use the `READ` fields table; they used `search` four times at 4 to 5.5 KB a reply and twelve shell calls for pins (AXT-02, A3c).

## Work, in order

1. **Replace the text.** Build the strings below, exactly, as constants (`INSTRUCTIONS_BODY` plus the two starts of A2a; `OPEN`; `DO`; the `render` and `search` descriptions). The bytes are measured by me with `wc -c` on the text as written here, before escaping: instructions 2,226, `do` 891, `open` 289, `render` 245, `search` 277.

   **Instructions (local).** The first sentence group is A2a's `INSTRUCTIONS_START_LOCAL`; the attached variant, `INSTRUCTIONS_START_ATTACHED`, is "Kelvin edits KiCad 10 designs through the app that has the design open. One `do` call does a task: {code, save: true}. `open` returns the digest of the open design." and the attached body drops "`open` only returns the digest" and "a new design is ...". The rest is shared.

   ```
   Kelvin edits KiCad 10 designs. One `do` call does a task: {path, code, save: true}. path is a project folder, .kicad_pro, .kicad_pcb or .kicad_sch; a new design is {path, create: true}. `open` only returns the digest. The reply lists what changed, the DRC and ERC rules that got worse or better, and the files written: that is the proof. Without save a change stays in memory; {undo: "undo"} takes it back.
   code is a JavaScript function body; return a short answer. kelvin.* is synchronous. Reads (find, measure, lib, drc.local) take and give mm; apply, query and board.* take whole nm, so write mm(1.27). Names: R1, U3.14, +3V3, F.Cu, or a #handle from a result.
   START: kelvin.build({parts, nets, rails, board}) makes the schematic from parts and nets, sets footprints, updates the board and places it. kelvin.lib.find, .symbol and .footprint give pins, pads and sizes from the libraries: use them, not guesses.
   READ: kelvin.find({kind, ref, value, net, layer, near, radius, box, fields, limit}) returns an ARRAY of rows; kinds part pad net track via zone symbol pin label sheet shape. kelvin.drc() and kelvin.erc() return {errors, warnings, rules, violations}; kelvin.drc.local({parts}) checks around a change. kelvin.measure(a, b) gives the gap and the rule that applies. Also kelvin.item, properties, rules, board.outline, query.
   CHANGE: kelvin.apply(command, args), or an array of {command, args}; a script that throws changes nothing. Names in one apply are read before it runs: place in one apply, route in the next. Common: board.place_footprint, board.route {from, to, net}, board.autoroute {nets, max_seconds}, zone.fill, board.stitch_vias, item.move, item.set, board.update_from_schematic.
   LONG RUNS: a call over 45 s returns job: jN. do {job, wait} waits; {job, stop: true} stops and keeps what is checked; {limit: seconds} caps a run. A stopped route lists what is left and the call that continues.
   FILES: kelvin.fab({folder}) writes gerbers, drill, BOM and positions, with a preflight. kelvin.export.layers({layers, picture: true}) and render {marks, save} draw pictures that show in the reply.
   Anything else: `search` with plain words ("differential pair", "bom", "3d render"); it returns at most 5 signatures.
   ```

   **`do` description** (local; the attached one removes "path opens a design on the first call; create: true makes a new project there." and adds "A change is a proposal: the call returns when the user accepts or rejects it, and cancelling the call withdraws the proposal."):

   ```
   Changes or reads the design in one call: code (a JavaScript body using kelvin.*, see the server instructions), plan (engine commands in order), plugin, or undo. path opens a design on the first call; create: true makes a new project there. After a change it runs DRC and ERC and returns what got worse or better than the saved files, with new violations as #handles that any name takes. save: true writes only when the files gain no error, keep their design rules and no pad leaves its net; a refusal says why and, where it can be allowed on purpose, the accept: [..] that allows it. preview: true changes nothing. verify narrows the checks; none skips them and the save guards. wait, limit, job, stop: long runs, see the instructions. plugin {action: "scaffold", id} returns the text of its two files; overwrite them, then {action: "test" or "run", id, params}, with save: true on the run.
   ```

   **`open`**: "The digest of a design: board, layers, counts, pours, net classes, reference ranges, sheets, unrouted. Needed only for the digest: `do` opens a design itself when given path. `focus` adds one part, pad, net or symbol; `check` adds the violations (`erc` for the schematic). Lengths are mm."
   **`render`**: "Draws the board or a schematic sheet as a PNG. `focus` crops to a part, pad, net or symbol; `violation` to a numbered violation of the last check; `box` to an area; `marks` adds labelled callouts; `save` also writes the file inside the project."
   **`search`**: "Finds kelvin API calls, engine commands and queries by words: at most 5 per need, one line each with its signature. Separate needs with `;`. Words that ask how to do a job (start a design, route a board) return a recipe. An exact name (kelvin.find) returns its full signature."

   Estimated budget, derived and not measured (I could not build): descriptions 1,702 bytes (from 2,617), instructions 2,226 (from 4,050), schemas grow by about 650 (A2a `accept`, A3a `create`, A3d `marks` and `save`, A4b `wait limit job stop discard recover`), so `tools/list` about 4,330 and the sum about 6,560. New caps in the test: instructions 2,500 characters, `tools/list` 4,500 bytes, sum 7,000 bytes. Print the real numbers with `--nocapture` and put them in the commit; if a cap is exceeded, cut words from `do` and `FILES` first.
2. **Check each claim against the code the day this lands**, in this order, because the other packages may have changed a name: `kelvin.build` arguments (A3b), `kelvin.lib.find/symbol/footprint` (A3c), `kelvin.measure` (A3d), `kelvin.fab` (A3e), `create` on `do` (A3a), `accept` (A2a), `wait/limit/job/stop` and the default `wait` of 45 (A4b owner decision 1), the finding kinds `pin label sheet shape` (A3a, A3c), `max_seconds` (R0b), "Reads take and give mm" for `lib` and `measure` (A3c, A3d: if either answers in nm, say so in the text), `board.update_from_schematic` and `board.stitch_vias` (still commands). Change the text where a name differs; do not change the code to match the text.
3. **Where each removed fact now lives.** The `find` fields by kind, the `drc` item shapes, `board.net_inspector`, `design.audit`, `board.footprint_field_table`, `kelvin.board.zonesAt`, `board.route_diff_pair`, `board.edit_text_and_graphics`, `board.exchange_footprints`, the schematic commands (`field.set`, `schematic.annotate`, `wire.add`), `board.repeat_layout`, `board.repeat_sheet`, the gerber, drill, position and BOM command lines, and the 3D render command are found by `search` (A3c: signatures with types and units, recipes). Confirm it by running `search` for each of these once and reading the answer: if `search` does not return it in the first 5 hits, fix the words in `reference.rs` or add a row to `recipes.tsv` (rows for "3d render" and "bom" at least), not the instructions.
4. **Delete leftovers.** `codemode::INSTRUCTIONS` (legacy surface) is not changed here: the legacy surface and `--full-tools` are unchanged by this release. `kelvin.d.ts:190` was fixed by A1a. Delete `INSTRUCTIONS` bytes counted in `docs/ax/scoreboard.md` only if the scoreboard prints them (grep; a stale byte count is a false claim).
5. **Tests.**
   - `every_name_in_the_always_on_text_exists` (guards the contract; kind: the text agents read must be true): parse the instructions and descriptions, take each `kelvin.<name>` and each `board.*`/`zone.*`/`item.*` command, and assert it resolves in the reference (`ax::reference`) or the JS prelude. Break it: add `kelvin.nothing` to the text; it fails.
   - `the_text_does_not_name_a_benchmark_part` (guards the leak; BEN-01 pinned): the strings `U2.14`, `C50`, `rail_mismatch`, `missing_3d`, `ref-range-delimiter`, `repeat_sheet` appear in no always-on constant. Break it: restore one.
   - The budget test at `session.rs:430` with the new caps; the A2a test that the attached text has no `path`; the installed-skill test (`install.rs:531`) unchanged and green.
6. **Measure, then keep or cut.** Using the A1b arms on the `weekly` plan (about 30 USD per plan by A1b's estimate): run (a) the old text (build of `fbc72a129`), (b) the new text, (c) `kelvin-bare` (`KELVIN_MCP_INSTRUCTIONS=none`, tool descriptions only). Keep the new text only if, against (a), the pass rate on the dev and sealed jobs is not lower and the median cost and the median number of `search` calls are not higher, with the confidence rule of A1b's `claim.rs`. If (b) loses to (a) on any task family, ablate: add back one block at a time (START, READ, CHANGE, LONG RUNS, FILES) in separate arms and keep the blocks that earn their bytes; a block that does not move pass rate or cost by the pre-registered margin is deleted. Record every arm's numbers in `docs/ax/text-budget.md` (one table). If (c) matches (b), say so there: it means the instructions add nothing but cost, and the owner decision below applies.
7. **Say the budget in the repo.** `docs/ax/text-budget.md` (new, one page): the caps, why 2,500 (Claude Code's cut, unverified), the rule "a sentence enters the always-on text only with a measured effect on an unseen job, never because a benchmark task failed".

## Proof

- Before and after bytes of `initialize.instructions` and `tools/list` from a real `kelvin mcp` session (`printf` the two requests through the binary and `wc -c`), in the commit message.
- The tests of step 5, each seen failing once.
- The weekly-plan table of step 6 in `docs/ax/text-budget.md`, with the run ids. I did not run any of this; the 6,560-byte figure is arithmetic on text I counted, not a measured reply.
- `cargo xtask comments`, `dup-fn`, `file-size` stay green.

## Out of scope

- The legacy ten-tool surface text and `--full-tools`.
- The skill text installed by `kelvin install` beyond what it embeds from `INSTRUCTIONS` (`ax/shell.rs:380`).
- Words for tool errors and hints (A2a, A2b).
- Translating the text to other languages.

## Owner decisions

1. If arm (c) (no instructions at all, descriptions only) matches arm (b), should the instructions go to a one-line pointer? Recommendation: decide from the measured table; if equal on pass rate and cost, ship the shorter text (a five-line instructions block) and keep the verbs in the `do` description. Without an answer: ship (b) as written.
2. The `FILES` and `LONG RUNS` blocks name verbs that only exist after A3e and A4b. If either package is cut from the release, delete its block here before shipping: the text must never name a verb that does not exist (the test of step 5 enforces it for `kelvin.*` names, not for `do` arguments: add `wait limit job stop accept create` to its list).

## Dropped

None.
