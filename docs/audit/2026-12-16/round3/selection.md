# kelvin do: select paths into nested and large script results

Date: 2026-12-17. Scope: shared v02. Owner files: `crates/ax/src/do_keys.rs`, `crates/ax/src/do_keys/select.rs` (new), tests in `crates/ax/src/codemode.rs`. No Cargo, no JS, no shared help text, no git write, no build.

**Status: written, not compiled.** The parent builds and proves. What was done here: the failures were reproduced on a copy of `~/kelvin-build/target-tokens16/perf/kelvin` (built 2026-12-17 08:33) with `KELVIN_OFFLINE=1`, a scratch `HOME`, `TMPDIR` and `KICAD_CONFIG_HOME`, and a private copy of `demos/pic_programmer` (scratch folder `~/kelvin-build/tmp-tokens16/nested-review`, 85 MB, no KiCad process started). The new code was read against the rustc rules by hand and `rustfmt --edition 2024 --check` parses all three files. Every test below is unproven until the parent runs it and applies its break.

## The failure, before (real binary)

Script: `const check=kelvin.inspect({refill:true});return {check,parts:kelvin.footprints()}` keeps the original as `r1`: `{check:{$kelvin:"brief",summary,details},parts:[...]}`. The reply shows `check` as its summary, so the shown layout (`check.drc.rules`) and the kept layout (`check.details.drc.rules`) differ. A script that returns `kelvin.inspect(...)` directly keeps only the details, so there the shown layout and the kept one differ again (`/drc/rules`, no `details`, no `summary`).

| Agent guess | Reply before |
| --- | --- |
| `job r1, select /drc/rules` | `r1 has no /drc/rules. At root: check, parts` |
| `select /result/check/drc/rules` | `r1 has no /result/check/drc/rules. At root: check, parts` |
| `select /check/drc/rules` | `r1 has no /check/drc/rules. At /check: $kelvin, details, summary` |
| `select check.drc`, `params.snapshot.check.drc` | `do: select takes a JSON pointer like /parts/0 ...` (no pointer offered) |
| `code select /check/drc/rules` | the script already ran; `selection_error` only; retry costs a call |
| `code, snapshot:"r1"`, then `params.snapshot.check.drc` | `undefined` (canonical object is `params.snapshot.check.details.drc`) |
| top-level brief `r1`: `select /details/drc/rules`, `/result/drc/rules` | `r1 has no /details/drc/rules. At root: board, drc, erc, ...` |
| the only exact forms | `/check/details/drc/rules`, `/check/summary/drc/rules`; nothing says so before the miss |

`selection_probe.py` replays 15 steps (`selection_steps.json`) through a live `kelvin mcp`. On the baseline binary: **4/15 pass, 11 fail** (the 4 are the exact path, the two negative controls and the top-level brief read).

## What changed

`do_keys/select.rs` holds all selector logic (moved out of `do_keys.rs`). Reads go through `Reader::field`:

1. **Exact first.** A pointer that exists reads exactly as before. `resolved` is absent. Legacy selectors, `/*` wildcards, `~0`/`~1` escapes and paging are unchanged.
2. **Wrapper prefix.** If the root has no such key, a leading `/result`, `/snapshot` or `/params/snapshot` is dropped (the reply and the script call the kept value by those names). For a kept brief's details only, a leading `/details` is dropped too. Never when the root has the key itself.
3. **Gap search**, only when no exact path exists. From the node where the pointer stops, the remaining segments (up to the first `*`) are searched below it, skipping at most 3 object levels, never through an array. Then:
   - One hit: use it and say so in `resolved: {asked: used}` (a list when rows of a `*` resolve differently).
   - A brief's `summary` hit is dropped when the same path under `details` holds an equal value. Different values are not merged: both are offered.
   - A hit that only adds extra keys to another hit's path is dropped (`details/board` beats `details/summary/board`).
   - Several hits: no read. `r1 has no /errors. 2 paths end that way: /check/details/drc/errors, /check/details/erc/errors. Select one of them.` (6 shown, then `and N more`.)
   - None: the old error. A brief node now lists `details, summary (a brief: details has the full data, summary what the reply showed)` and no longer `$kelvin`.
4. **Never swapped.** An explicit `/summary` or `/details` segment that exists is never rewritten into the other. On a kept brief whose root has no `summary`, `/summary/...` is refused with the root names (the summary shown in the reply is not kept).
5. **Not a pointer.** `check.drc.rules`, `params.snapshot.check.drc`, `result.rows[0].id`, `/a~b` stay refused before the script runs, now with `Try /check/drc/rules.` (dotted names and stray `~` only; junk gets no suggestion). Nothing converts silently.
6. **Hint.** A nested-brief result names its brief: `/check is a brief: full data is /check/details (keys: ...). Select /check/details/drc or the shorter /check/drc; in code params.snapshot.check.details.` One line, replacing the old generic sentence.
7. **Snapshot untouched.** `params.snapshot` is still the canonical stored object, brief wrappers included. Pinned in `codemode.rs`.

Reply when a path was rewritten (toon), job read: `result: [...]`, `result_bytes`, `select: /check/drc/rules`, `resolved: {"/check/drc/rules": "/check/details/drc/rules"}`. The same key is on every page of a large selection.

## Proof to run (parent)

`cargo test -p kelvin-ax do_keys codemode` then, against the new binary and scratch folder: `python3 docs/audit/2026-12-16/round3/selection_probe.py PATH/kelvin` (expect 15/15; baseline is 4/15). Expected probe replies were derived from the code, not yet observed.

| Test | One-line break that must fail it |
| --- | --- |
| `select::a_path_that_skips_a_brief_wrapper_reads_its_details_and_names_the_path_used` | `const SKIPS: usize = 3` to `0`; or in `Search::visit` change `Some(self.keys.len())` to `None` (twin no longer dropped, `/check/drc/errors` turns ambiguous) |
| `select::an_exact_path_wins_and_an_explicit_summary_or_details_is_never_swapped` | in `unwrapped` change `root.get(key).is_none()` to `true`; or drop `&& other.value == hit.value` from the twin filter (the differing brief then reads `details` silently) |
| `select::an_ambiguous_or_distant_path_names_the_exact_paths_and_picks_none` | in `relocate` return `Found::One(many[0].value, pointer_of(&many[0].keys))` for `many`; `SKIPS` 3 to 4 (`/e` resolves) or 3 to 2 (`/d/e` fails); make `within` return `false` (nearest test fails) |
| `select::rows_keys_with_slashes_and_tildes_and_batches_resolve_one_by_one` | delete `used.push_str("/*");` in `walk`; or make `escape` return `key.to_owned()` |
| `select::the_details_of_a_top_level_brief_...` | delete `keys.details_only.insert(id.clone());` in `take_kept` |
| `select::a_non_pointer_select_is_refused_with_the_pointer_it_probably_meant` | make `dotted` return `None`; or make `escaped_tildes` return `text.to_owned()` |
| `select::a_nested_brief_hint_names_the_select_paths_...` | in `take_kept` use the old sentence (`outline` to `None`); or make `briefs_hint` return `None` |
| `do_keys::a_first_call_selects_with_the_path_the_reply_showed_and_says_which_path_it_read` | delete `page["resolved"] = Value::Object(resolved);` (inline branch of `read_kept`); or make `Selection::parse` accept dotted names |
| `codemode::a_nested_brief_result_keeps_its_canonical_object_...` | in `answer` change `if out.format != Format::Json` to `if true` (kept original gone); or `unwrapped` stops stripping `/result` |

No one-line break reaches two assertions on purpose: `/reference` over `{parts:[{reference}]}` and `/e` beyond the skip budget are negative controls that pin the design (the gap search enters objects only; the array rows are never entered, so a break needs a code change in `Search::visit`). Existing tests of the old messages (`At /A~1B/0:`, `array indices 0 through 0`, `select[1]: r1 has no /rows/1/net. At /rows/1: name`, `invalid select indices [0, 2]`) stay valid and act as the legacy-selector control.

## Risks

| Risk | Handling |
| --- | --- |
| A fallback reads a different field than meant | Only when no exact path exists, only one hit after the three drops, always reported in `resolved`. Two equal numbers in sibling objects still count as two hits (`/errors`). |
| `summary` and `details` hold different data | Both offered; neither picked. `/check/drc/count` (summary only) reads the summary and says so. |
| Gap search cost | 50,000 node visits and 64 hits at most, per path; selection runs on at most 1 MiB. |
| Hint gets longer (one nested-brief sentence, about 40 tokens, only on nested results) | The old generic sentence goes. No help, schema or tool text changed. |
| `resolved` appears in replies that scripts parse | New key only on rewritten paths. |
| Shown paths with `*` | `resolved` keeps the `*` template (`/rows/*/c/details/hits`), valid to paste. |
| Unverified | Compile, run, the 15-step probe, the real shape of `kelvin.inspect` details (it has its own `summary` key, handled by the nearest rule). |

## Not done, on purpose

- Accepting dotted names: refused with a suggestion, never converted (no input swaps kind).
- Changing `params.snapshot` or flattening briefs in the stored object.
- JS prelude, `kelvin.d.ts`, shared help: the parent wires them. Suggested help line: "`select` takes the pointer the reply showed (`/check/drc/rules`); a path under a brief is found in its details and the used path comes back in `resolved`."
