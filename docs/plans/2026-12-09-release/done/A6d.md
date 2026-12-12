# A6d Datasheet pages: `kelvin.datasheet` finds a phrase, lists the headings and reads one page
Lane: A-3 lane A6d   Model: Ember 1.1   Branch: t3/a6d   Commits: 38ce04931..8a2f9d13f plus this record
Files changed: 8, largest: plugins/src/datasheet.rs 409 (new, tests included), engine parts/datasheet/text.rs 28, plugins host.rs 12, kelvin.d.ts 10, engine ax/recipes.tsv 2
Steps done: 1 engine outline(); 2 host operation with run cache; 3 the three replies; 4 teaching errors; 5 prelude, d.ts block, two recipes
Steps not done: Proof's real-corpus hand run (no PDF in the checkout and the lane builds nothing; lead to run the verb on one real datasheet on the seat and paste the outline)
Anchors moved or gone: none gone; the host "datasheet" arm is the existing kelvin.parts.datasheet, so the new verb uses the internal op datasheet_read
Ran: nothing, batch-built (EXECUTION section 4 and the lead's "you build nothing"); all changed code read twice for compile errors, no cargo run
Tests added:
- find_returns_the_page_and_a_snippet_of_a_phrase: phrase only on page 2, page 2, snippet holds it, total 1 (the page+find refusal is asserted in the same test); seen failing: no
- a_table_row_is_joined_with_bars: page text holds the line `1 | VDD | Power`; seen failing: no
- the_outline_keeps_headings_and_skips_a_repeated_contents_page: a contents-page heading kept once, the same heading on page 2 skipped; seen failing: no
- an_encrypted_pdf_and_a_non_pdf_each_say_what_to_do: encrypted says password/unlocked copy, non-PDF shows its first four bytes; seen failing: no
- a_page_over_the_cap_is_cut_at_a_line_with_a_cursor: 130-line page, first chunk at most 3072 B, next_from pages join to all 130 lines; seen failing: no
- a_missing_file_lists_the_pdfs_in_the_project: the missing-file error names sheet.pdf and other.pdf; seen failing: no
- a_file_outside_the_project_needs_level_all: level project refused with "needs level all", level all and an inside file read; seen failing: no
Scenes rendered and judged: none (no screen changed)
Deviations from the package:
- The page cursor is A8c's `from`/`next_from` pair (next_from is a line offset), not step 3's literal `more:` field
- datasheet() also takes the run cache and the permissions: the cache is step 2's run state, and a resolved path outside the project folder needs level all (absolute paths reach that gate; relative paths stay confined by outputs::inside as in parts.rs)
- A page out of range and a `from` past the end are teaching Failures naming the valid range, not value replies
- Find hits are one per page (first occurrence; snippet from whitespace-collapsed text) and total counts pages holding the phrase; an empty find list or phrase is refused; max is ignored outside find mode
- Wiring beyond Owns: the lib.rs mod line, the HostState cache field in host.rs, one kelvin_name line in reference.rs
Unsure about: the encrypted fixture is hand-made with zeroed /O and /U, so lopdf's decrypt("") path under it is unverified until the batch builds; the wide-gap table row and the Tm sizes in the helper PDF follow text.rs constants but were not run; find/page page numbers are index+1 while outline uses Page.number (index+1 when 0)
Lead's verdict: accepted into int/A-3 with three fixes at the batch: a plugin could read any PDF by absolute path (now only an agent at level all reaches outside the project); a phrase of two words never matched; the cached pages were copied on every call. 10 tests pass on the PC and each of the 7 new ones was seen failing
