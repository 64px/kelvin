# A8c Cursors and byte budgets: no reply is cut without a way to the rest

| | |
| --- | --- |
| Track | Agents, second pass |
| Executor | **Muse Ember 1.1**, under the Sonnet lead of group A-2 (staffing ruling of 2026-12-09: Ember builds, a Sonnet lead briefs and reviews). Written first for: Sonnet 5.5: it changes the reply shape of `find`, `check`, `search` and script results, which every other agent package reads. The lead reads that reason and checks that point of the diff first. |
| Reviewer | the Sonnet lead of group A-2 (it runs the Proof section itself and judges the snapshots), then the orchestrator at merge. This package was marked for the orchestrator's own review: that stands. Before the ruling: orchestrator |
| Size | M, about 850 changed lines (about 350 code, 500 tests) |
| Depends on | A4b (`do {job}` pages a kept reply), A3c (the typed `find` shapes), A3f (the `more` and `left_undone` words) |
| Blocks | A6b, A6c, A6d (their reply budgets), A9a |
| Owns | `crates/engine/src/ax/find.rs` (a `from` argument and `next_from`), `crates/engine/src/ax/check.rs` (the same), `crates/engine/src/ax/reference.rs` (`search` offset), `crates/plugins/src/report.rs` (the cut result: store it, name the cursor), `crates/ax/src/ax/surface.rs` (schema: `from`), `crates/engine/src/ax/budget.rs` (new: the byte table), `crates/ax/src/do_tool.rs` (page a kept reply) |
| Shares | `report.rs` with A3f and A4b; `surface.rs` with A3c and A5 |

## Outcome

- `find`, `check`, `search` and a script's result take `from` (an opaque cursor or a row offset) and say `next_from` when there is more. No reply says "N matches, showing 30" without the call that shows the next 30.
- A script result that is cut at 6,000 bytes (`report.rs:11` `REPLY_RESULT_BYTES`; 24,000 held in `RESULT_LIMIT` at `:10`) is kept for the session, and the reply says `result_id` and `do {job: "<id>", from: n}` (the same paging that A4b gives a lost reply). Today it says "filter, slice or count in the script for the rest" (`report.rs:12`), and the rest is gone.
- Each verb has a byte budget in one table (`budget.rs`): `find` 4 KB, `check` 3 KB, `search` 2.5 KB, a script result 6 KB, a picture's text 1 KB. A test fails when a corpus call exceeds its budget, so a new field cannot grow a reply unnoticed.
- Replies list the largest part last, so a client that cuts at its own limit loses the least useful part first.

## Findings covered

| Id | Sev | One line | Anchor (commit `defff1147`) |
| --- | --- | --- | --- |
| AG-16 | S2 | no cursor on `find`, `check`, `search` or script results; a result over 6 KB is cut with no way to the rest; reply sizes are not guarded | `crates/plugins/src/report.rs:10-12,155` (`RESULT_LIMIT`, `REPLY_RESULT_BYTES`, `TOO_LARGE`, `compacted`); `crates/engine/src/ax/find.rs:322-352` (the "higher limit" hint multiplies the limit by 4); `crates/ax/src/ax/surface.rs:73` `find_schema` |

## How the code works today

- `find` takes `limit` (default `DEFAULT_LIMIT`, 50) and, when there are more matches, its `next` hint is "the same query with a higher limit" with the limit ×4 (`find.rs:351-352`). A bigger limit makes a bigger reply, and a client that wants the rows 51 to 100 gets rows 1 to 200.
- Script results: `report.rs` measures the JSON result; above 6,000 bytes it keeps the start and writes `result_start`, `result_bytes` and a hint (`:150-156`). The tail is not stored.
- `search` takes `limit` (default 8, `search_schema`) and returns the top matches; there is no offset.
- Router spec 10.7 sets the pattern for a long answer: a hard byte budget per verb and an opaque cursor (cited in `AG0` 5.7; not re-read here).
- The transcripts (`AG0` 4b) show `do` replies with a median of 488 B (`v02`) and 1,217 B (`axeff8`), and 8 of 136 `axeff8` replies above 6,000 B (up to 7,659 B); so cuts happen on real work. How often an agent then lost data is not measured.

## Work, in order

1. **The table.** `budget.rs` with the bytes above and `fn within(verb, text) -> bool`. Numbers are a starting point: the executor measures the 95th percentile on the corpus calls of the A1a suite and sets each budget at that value rounded up, except where a budget is lower than today's median (then it is the median).
2. **`find` and `check`.** Add `from: usize` (row offset; opaque to the agent: it copies `next_from`). `find` returns `next_from` instead of the ×4 hint; the hint text becomes "the next rows: find with from: 50". A `check` page is by rule and then by violation: `from` indexes the violation list that `check` numbers (A2a keeps the numbers across scripted checks).
3. **`search`.** `from` as an offset into the ranked list; `next_from` when more than `limit`. The recipe rows of A3c are ranked first and are not repeated on page two.
4. **Script results.** When `compacted` cuts, store the full value (at most 24,000 bytes, the existing `RESULT_LIMIT`) in the session under an id (`r1`, `r2`, the last 8 kept) and reply with `result_id` and the call `do {job: "r1", from: 6000}`; A4b's job table is the one store (an id namespace for kept results; if A4b has not landed the executor stops and says so). A value over 24,000 bytes keeps its start and says "too large to keep: slice in the script", as today.
5. **Largest last.** In `find`, `check` and `summary` replies put the `rows` or `violations` array after `next` and `warnings`, so the cut-off part is the long one. Check each serializer's field order; most are `struct`s with `Serialize` (`report.rs` builds maps: `serde_json` map order is key order, so the executor sets order by construction).
6. **The test of budgets.** A table of corpus calls (the 12 benchmark-independent calls of the A3c recipes: a summary, a find of 50 parts, a check, a search) with their budget; the test fails when one is over.

## Proof

| Finding | Before | After |
| --- | --- | --- |
| AG-16 | find 51 to 100 costs a reply of 200 rows; a cut script result is gone | `from: 50` returns rows 51 to 100; `do {job: "r1", from: 6000}` returns the tail |

- `a_page_two_of_find_has_the_rows_after_page_one_and_nothing_twice` (property over limits and offsets on a corpus board: pages concatenated equal the unpaged list). Break: off by one in `from`.
- `a_cut_script_result_can_be_read_to_the_end` (pins AG-16): a script that returns 20 KB; the pages joined equal the value. Break: store only the first 6 KB.
- `replies_stay_within_their_budget_on_the_corpus_calls` (guards the budgets; a gate more than a unit test). Break: add a 2 KB field to `find`'s rows.
- No test that the table has the numbers that the table has.

## Out of scope

Compression of rows (A3a's compact form decides the row text). A cursor that survives a change of the design (a cursor is for the revision it came from; after a change it is refused with "the design changed; run the call again").

## Owner decisions

None. The budgets are mine; they are one table.

## Dropped

Server-side `grep` of a kept result (the agent can slice in a script). Not verified: that A4b's job table can hold a kept result (`A4b-long-jobs-and-recovery.md` names "a reply the client never received"); the executor reads it first.
