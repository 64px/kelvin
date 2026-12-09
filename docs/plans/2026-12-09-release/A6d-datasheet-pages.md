# A6d Datasheet pages: `kelvin.datasheet` finds a phrase, lists the headings and reads one page

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-3 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Ember 1.1: one read verb on a text extractor that exists; the reply fields, caps and tests are spelled out. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-3 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. Before the ruling: Sonnet 5.5 |
| Size | M, about 650 changed lines (about 300 code, 60 d.ts and recipes, 290 tests) |
| Depends on | A3c (the block layout of `kelvin.d.ts`, `recipes.tsv`), A8c (the cap and the cursor for a long page) |
| Blocks | A9a (a review row "datasheet limits checked" can use it), A9d (the `library` family reads a datasheet) |
| Owns | `crates/plugins/src/datasheet.rs` (new), `crates/plugins/src/host.rs` (one `"datasheet"` arm), `crates/plugins/src/prelude.js`, `crates/plugins/kelvin.d.ts` (one block each), `crates/engine/src/parts/datasheet/text.rs` (one public function `outline`, nothing else), `crates/engine/src/ax/recipes.tsv` (two rows) |
| Shares | `host.rs`, `prelude.js`, `kelvin.d.ts` with the other agent packages (separate blocks); `crates/plugins/src/parts.rs` is read, not edited (the file resolution of `datasheet` there is the model) |

## Outcome

- `kelvin.datasheet({file})` answers in under 2 KB with the page count and an outline: the headings of the document with their page numbers.
- `kelvin.datasheet({file, find: ["absolute maximum", "VDD"]})` answers, for each phrase, the pages that hold it with a 100-character snippet each, at most five hits per phrase.
- `kelvin.datasheet({file, page: 7})` returns the text of page 7 in reading order. A line that has two or more cells (a table row) is joined with ` | `. A page over 3 KB is cut with a cursor (A8c).
- The verb that C0 names as missing for FRIC-09 (a footprint against the datasheet's land pattern), FRIC-20 (review against datasheets) and FRIC-33 (compare parts) exists. Reading is the agent's job; the verb does not judge.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-04 | S2 | An agent can read a datasheet only through `kelvin.parts.datasheet`, which returns a part spec for SOIC and SOT-23 packages and nothing else; no verb reads a page, a heading or a table | `crates/plugins/kelvin.d.ts` `KelvinParts.datasheet`; `crates/plugins/src/parts.rs:30`; `C0-convenience-cut.md` (FRIC-09, 20, 33 "agent: Later" because the verb is missing) |

## How the code works today

- `crates/engine/src/parts/datasheet/text.rs:200` `pages(bytes) -> Result<Vec<Page>, PartError>` extracts text with the `pdf_extract` crate: at most 64 MB and 600 pages (`:7-8`), encrypted files decrypted with an empty password, a panic inside the extractor caught (`catch_unwind`). `Page { number, lines }`, `Line { y, size, cells }`, `Cell { left, right, size, base, text }`; `Line::text` joins cells with two spaces; `Page::text` joins lines with newlines. `size` is the font size, so a heading is a line whose `size` is larger than the page's median.
- `pins.rs:204` `tables(pages) -> Vec<PinTable>` finds pin tables; `package.rs` finds land patterns. `kelvin.parts.datasheet` calls `read(&bytes, &Hint)` (`parts.rs:40`) and reports `PartError` text on failure.
- File resolution in `parts.rs:31-36`: a path in `reach.reads` (what a plugin was granted), else a path inside the project folder (`outputs::inside`). The permission is `files.read`.
- No PDF rasteriser was found in the engine (not verified: `rg -i "rasteri|pdf" crates/engine/src` is the executor's first command). A page picture is therefore not in this package.
- The fixtures under `parts/datasheet/fixtures/` are text files (`ti-soic8.txt`, `microchip-sot235.txt`, `diodes-sot25.txt`), not PDFs. Tests need PDFs.

## Work, in order

1. **Outline in the engine.** In `text.rs` add `pub fn outline(pages: &[Page]) -> Vec<(usize, String)>`: for each page the lines whose `size` is at least 1.25 times that page's median line size, at most 80 characters, with one cell, not all digits; keep at most 40 for the document (the first 40 in page order). Why in the engine and not the plugin: the extractor's line model lives there and the function is testable without the host. Trap: a table of contents page repeats every heading; skip a heading whose text equals one already kept.
2. **The host operation.** `crates/plugins/src/datasheet.rs`: `pub(crate) fn datasheet(engine, reach, args: DatasheetArgs) -> Result<Value, Failure>` with `file` (required, same resolution as `parts.rs:31-36`: copy that code into a shared helper in `outputs.rs` if the copy would exceed five lines), `find` (list of phrases), `page` (1-based), `max` (hits per phrase, default 5). Exactly one mode per call: `page`, else `find`, else the outline; `page` with `find` is refused with "give page or find". Read the bytes once and cache the extracted pages for the run (a `HashMap<PathBuf, Vec<Page>>` in the run state), because an agent calls it several times on the same file.
3. **Replies.**
   - Outline: `{file, pages, outline: [{page, title}]}`.
   - Find: `{file, pages, found: [{phrase, hits: [{page, snippet}], total}]}`; case-insensitive, whitespace-collapsed match over `Page::text` with cells joined by one space; the snippet is 100 characters centred on the hit, with `...` at cut ends; a phrase with no hit has `total: 0` and the reply adds `note: "no page holds this; the PDF may be scanned (no text layer)"` only when the document's total text is under 200 characters.
   - Page: `{file, page, pages, text}` where a line with two or more cells is `cell | cell | cell`; a page that is out of range answers with `pages` and the valid range. Over 3 KB: cut at a line boundary with `more: <cursor>` (A8c).
4. **Errors that teach** (A8a's contract): a missing file lists the PDFs found in the project folder (at most 10); a file that is not a PDF says so with the first four bytes; an encrypted file that an empty password does not open says "it is encrypted and needs a password; save an unlocked copy in the project".
5. **JavaScript, types, recipes.** `prelude.js`: `kelvin.datasheet(options)` beside `kelvin.parts`. `kelvin.d.ts`: the block with the three reply types, one example that uses generic words ("thermal resistance", "pin configuration"). Recipes: "read a datasheet" and "find the absolute maximum ratings of a part".

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-04 | `kelvin.parts.datasheet({file})` on a PDF that has no SOIC or SOT-23 pin table fails with "choose another package column"; no call returns a page | the three modes answer on the same PDF |

Tests (the PDF is built in the test: a helper of about 30 lines writes a two-page PDF 1.4 with a heading of 18 pt, body lines of 10 pt and one table row of three cells; no binary fixture is committed):

- `find_returns_the_page_and_a_snippet_of_a_phrase` (checks logic against a hand-written document): the phrase on page 2 only; expected `page: 2`, snippet contains the phrase, `total: 1`. Break: return `page: 1` for every hit (an off-by-one in the page index).
- `a_table_row_is_joined_with_bars` (checks logic): `1 | VDD | Power` for the three cells. Break: join with spaces.
- `the_outline_keeps_headings_and_skips_a_repeated_contents_page` (pins the trap of step 1). Break: remove the duplicate skip.
- `an_encrypted_pdf_and_a_non_pdf_each_say_what_to_do` (guards the error contract for this verb). Break: return the raw `PartError`.
- `a_page_over_the_cap_is_cut_at_a_line_with_a_cursor` (guards A8c's budget for this verb). Break: cut at a byte.

No oracle applies. Real corpus: run the verb by hand on one real datasheet PDF that the stream has (the executor names it in the progress file) and paste the outline reply in it.

## Out of scope

- A page picture and any table extraction beyond `|` joining: later; `kelvin.parts.datasheet` stays the pin-table reader.
- Downloading a datasheet from a field URL: no (no network in this verb). The reply for a URL passed as `file` says to save the PDF into the project.
- Judging a footprint against a datasheet: the A9a review or an agent's own reading.

## Owner decisions

None.

## Dropped

Nothing. Not verified: whether a scanned datasheet is common among the parts that agents meet; the `note` of step 3 only reports it.
