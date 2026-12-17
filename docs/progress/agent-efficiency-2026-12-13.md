# Why Sonnet spent more with Kelvin

13 December 2026 · Windows · Kelvin b59a32e3c · KiCad 10.0.8 · Claude Code 2.1.346 · Sonnet 5.5

**Kelvin saved writing and lost on repeated reading.** For the same eight design jobs, Sonnet produced 9% fewer output tokens with Kelvin. It needed 370 model responses to finish, against 131 with KiCad. Each response carried more accumulated history, particularly while finishing the board. Together those effects drove a 42% cost premium.

This is a diagnosis of the stopped run. It cannot tell us how much the previous version improved, whether the effect holds across other models, or which product is better in general.

## What the comparison actually measured

The 31 scored jobs comprise 16 Kelvin designs, four Kelvin routes, three Kelvin reviews and eight KiCad designs. Only eight designs have both results. Their job specifications match exactly, including one repeat of the first design. Excluding that repeat gives $6.8669 against $4.7463, a 45% premium. Jobs overlapped on the PC, so elapsed time cannot establish a speed advantage.

| Eight matched designs | Kelvin | KiCad with skill |
|---|---:|---:|
| Recorded cost | $7.6697 | $5.4043 |
| Original strict passes | 6 | 8 |
| Passes when graded at the actual project root | 8 | 8 |
| Designs with no DRC warnings at that root | 6 | 8 |
| Model responses with usage | 370 | 131 |
| Tool requests | 534 | 147 |
| Flagged tool errors | 48 | 7 |
| Output tokens, all billed models | 246,627 | 271,316 |
| Cache writes | 747,351 | 534,900 |
| Cache reads | 22,127,509 | 5,510,497 |
| Mean cached tokens read per response | 59,804 | 42,065 |
| Text returned by tools, bytes | 849,077 | 237,546 |
| Visual results | 55 images | 16 images and 13 PDFs |

The cost difference comes from **$1.66 more in cache reads and $0.85 more in cache writes**, offset by $0.25 less generated text. Uncached input adds about $0.001. The Sonnet breakdown uses the rates implied by the recorded per-model usage and cost across all 24 completed designs. The same coefficients reproduce all 24 to rounding. The totals include the small secondary model charges. These are recorded costs, not an invoice.

The average first input was 12,165 tokens with Kelvin and 9,465 with KiCad. By response two, after KiCad loaded its guide, the means were 14,770 and 16,308. By the final response they were 102,550 and 73,981. The persistent problem was the number and size of later exchanges. A cached token can be read many times.

## What happened in the transcripts

### 1. The KiCad side started with a recipe

Every matched KiCad session loaded the [KiCad guide](../../xtask/src/bench_agent/arms/kicad-skill/SKILL.md) at call 1. It explains the file layout, library tables, pins, schematic, board, checking and export. The model wrote sizeable Python programs and edited and reran them. In seven sessions it even wrote a function named `astar`. These outcomes measure what Sonnet could build using those tools. They do not establish a KiCad autorouter advantage.

Correction after checking all 24 design session headers. The [runner](../../xtask/src/bench_ax/agent.rs#L110) installed Kelvin’s skill. All 16 Kelvin design sessions listed it. Its [description](../../crates/ax/src/ax/shell.rs#L431) says “do not load this” when the four MCP tools are connected. None invoked it. All eight KiCad sessions invoked their skill. Kelvin supplied [startup instructions](../../crates/ax/src/do_tool/text.rs). The [follow-up review](../plans/2026-12-13-agent-workflows.md) explains how to test whether different guidance helps. It supports batching. All eight sessions used `kelvin.build` and `kelvin.fab`. The agent still had to discover how to connect the steps. Kelvin had 313 do requests, 108 searches, 55 renders, 55 shell calls, two opens and one file search. KiCad had 110 shell calls, 29 reads and eight skill calls. One shell call can write and execute a whole program. Call counts measure interactions, not underlying operations.

### 2. The detailed lookup removed information the model needed

In K04 call 38 Sonnet asked for `board.edit_footprint_fields` with `detail: true`. It got `rows: json. An array with one object for each field, in order.` The [command definition](../../crates/engine/src/core/pcb_footprint_fields.rs#L45) already lists mandatory fields, types, offsets and units. [Exact search](../../crates/ax/src/ax/mod.rs#L620) calls [explained](../../crates/ax/src/ax/mod.rs#L482), which keeps only the first sentence for commands with arguments. The important part disappeared.

Calls 46–51 failed consecutively on width, value, visibility, italic, upright and orientation. Call 52 previewed a valid edit. Call 53 parsed raw footprint text with a regular expression to reconstruct the rows. Call 57 hit the mandatory-field rule. Kelvin already has a [readable field table](../../crates/engine/src/core/pcb_footprint_fields.rs#L30) and [full script help](../../crates/plugins/src/host.rs#L748). The error suggested help, but Sonnet kept guessing. In K03 it found the field table at call 40 and successfully changed visibility in call 43. The available route to a safe edit was too easy to miss.

K02 call 26 described stackup items as JSON. Calls 27–30 tried different keys and shapes inside JavaScript. Several caught exceptions and returned them as ordinary text. K07 call 24 did the same. Even the error count understates the work.

| Primary cause of flagged Kelvin results | Matched eight | All 16 Kelvin designs |
|---|---:|---:|
| Argument names, shapes, units, values | 26 | 32 |
| Missing query, wrong kind or incompatible filter | 7 | 17 |
| Wrong ID, object type, child or selection | 6 | 13 |
| Session state, wait, undo or acceptance | 3 | 8 |
| Path or library lookup | 1 | 5 |
| Geometry or rule protection | 3 | 9 |
| Shell or JavaScript failure | 2 | 3 |
| Total | 48 | 87 |

Each error has one primary category. Rejections include legitimate safety checks. Fourteen other matched Kelvin calls returned a specification error or a caught command, query or argument failure in a response that the protocol marked successful. A script can recover within that same call. The seven matched KiCad errors were shell failures, including file permissions, missing methods, a PDF tool and a report script.

### 3. Every design rediscovered project setup

All 16 Kelvin designs encountered missing symbol or footprint library configuration messages. All 16 used the shell around library tables. In K05 the warning appeared in 12 separate replies before the tables were handled. Agents could find stock parts, yet the resulting project still needed local configuration. K06 and K14 also had to deal with a custom Nano symbol.

All 16 made an exact search for `kelvin.build`. The first searches in the eight matched sessions returned 266–501 matches. In four cases even the returned text omitted `kelvin.build`. Of 108 searches, 82 requested detail, 70 had at least 100 matches and offered another page, and none requested another page with `from`. Agents usually reformulated the request. Returning more search results by default would add context without addressing this pattern.

[Creation](../../crates/ax/src/ax/mod.rs#L166) treats an extensionless path as a folder. The [grader](../../xtask/src/bench_agent/grade.rs#L358) requires the three named project files at the work root. K02, K03 and K11 saved the whole project and fab directory one level down. The prompt asked for a named project in the empty folder but gave no exact list of root paths. K05, K10, K13 and K15 explicitly moved or copied files back. K07 created a project named after the working directory and later rewrote names. K01, K12 and K14 tried a dot path and got a refusal. K01 later found stray dot-prefixed files.

The three nested outputs were copied to separate grading directories with only the enclosing folder removed. All three passed the same grader with zero ERC errors, DRC errors and unconnected items. K03 and K11 retained a silkscreen warning each. The original scores remain 6/8 matched and 13/16 overall. The diagnostic explains those failures, without certifying electrical function or manufacturability.

### 4. Finishing involved repeated edits, renders and checks

| Kelvin phase in matched sessions | Calls | Responses | Cache reads | Flagged errors | Images |
|---|---:|---:|---:|---:|---:|
| Before first build script | 61 | 37 | 568,254 | 2 | 1 |
| Build through setup and placement | 169 | 120 | 4,700,283 | 12 | 8 |
| First autoroute script until fabrication | 259 | 181 | 13,659,398 | 33 | 40 |
| First fabrication script through finish | 45 | 32 | 3,199,574 | 1 | 6 |

Boundaries are the first scripts naming `kelvin.build(`, a quoted `board.autoroute`, and `kelvin.fab(`. A response containing parallel requests falls in the phase of its first call. **76% of cached reads happened from the first routing attempt onward.** This includes silkscreen, zones, layout, schematic work, exports and checking. It is not a measure of router compute time or tokens attributable to one function.

Twenty-three replies containing an autoroute section returned 128,105 bytes of text. In K05 call 19 the agent returned the full edit result while Kelvin also supplied route and verification sections. In 65 calls an explicit ERC or DRC invocation appeared alongside a returned verification section. Those checks can have different scopes. Preserve full evidence and make the difference clear so agents can reuse a current result. The 108 searches alone do not explain the 387 extra tool requests.

### 5. The benchmark also needs repairs

The [byte counter](../../xtask/src/bench_ax/agent.rs#L315) includes encoded image data and text but skips document blocks. It recorded 13,019,673 bytes versus 1,921,610. Adding the 13 omitted KiCad PDFs adds 1,508,272 encoded bytes, making the ratio 3.8 times instead of 6.8. Bytes are not billed tokens. This counting error does not change the cost comparison.

The [cleanup policy](../../xtask/src/bench_agent/suite.rs#L242) removed successful non-design transcripts from this campaign. That leaves detailed routing evidence skewed toward failures. Preserve redacted call records for successes too. The [cost fallback](../../xtask/src/bench_ax/agent.rs#L270) estimated both timeouts without final model usage. Neither enters the cost comparison.

## Every matched run

K means Kelvin, C means KiCad with the skill. Numbers after a run ID refer to tool calls in the private index. Each pair below uses the same task and repeat. The two room nodes and the two pump monitors are distinct specifications.

| Pair | Design | Cost K / C | Calls K / C | Errors K / C | Model responses K / C |
|---|---|---:|---:|---:|---:|
| 01 | Door watch | $0.9682 / $0.6076 | 65 / 17 | 8 / 0 | 47 / 16 |
| 02 | Room node | $1.0037 / $0.6515 | 76 / 16 | 4 / 1 | 53 / 16 |
| 03 | Pump monitor | $1.2766 / $0.7439 | 82 / 20 | 5 / 0 | 58 / 18 |
| 04 | Room node | $1.0867 / $0.5834 | 71 / 17 | 11 / 2 | 52 / 15 |
| 05 | Bench probe | $0.7628 / $0.8408 | 48 / 22 | 2 / 2 | 34 / 21 |
| 06 | Pump monitor | $0.7466 / $0.6578 | 59 / 19 | 7 / 1 | 41 / 14 |
| 07 | Door watch | $1.0223 / $0.6613 | 73 / 19 | 6 / 1 | 48 / 17 |
| 09 | Repeat of 01 | $0.8028 / $0.6580 | 60 / 17 | 5 / 0 | 37 / 14 |

- **01**. K01 tried a dot path at 2, a reference in an ID field at 17, and acceptance when nothing awaited it at 32. Calls 40–45 repaired vias and tracks. Calls 46–53 tried multiple ways to edit labels. C01 built the schematic and board in scripts at 5–6 and iterated on the files. Both finished without warnings.
- **02**. K02 spent 14–30 working out how to configure four layers. The outline excluded two parts at 33. Calls 49–67 covered field visibility, board text and removal. The project stayed nested. C02 hit a missing Python method at 8, recovered in its board script and passed.
- **03**. K03 had a stopped route at 28, then tried an out-of-range wait. Calls 41–59 repeatedly edited zones and tracks, including a targeted attempt on /IO3 that still left one unconnected item at 52. It reached zero opens and retained one stock BMP280 silkscreen warning in the nested project. C03 used its own routing script at 12 and reported moving a silkscreen mark in a project-local footprint. Different choices about modifying stock artwork matter here.
- **04**. K04 made the repeated field guesses detailed above, then rendered and exported again. C04 recovered from a permission error and an empty list in a report script. Both passed. Pairs 03 and 04 together account for 46% of the total cost gap.
- **05**. Kelvin won this pair by $0.078. K05 undid its first attempt, moved parts, routed again, handled labels in bulk, and checked the exports. C05 wrote a large routing program and several fix scripts and encountered a PDF tooling issue. Kelvin produced 24,217 output tokens against 39,624. The saving paid for the extra history in this case.
- **06**. K06 had two build specification problems at 13 and 16, then resolved the Nano pin setup. Calls 30–36 tried setup and zone arguments. A safe clearance rejection at 40 led to a revised via placement. C06 recovered from a footprint copy failure. The cost gap was only $0.089 despite 40 extra tool calls.
- **07**. K07 tried three layer or stackup interfaces, undid route attempts and inspected raw design files. It had to rename the project at 65–68. At 72 it filtered mounting holes out of the placement CSV with a shell command. C07 recovered from a missing Python field method at 14. A pass does not show that the Kelvin export itself needed no manual correction.
- **09**. K09 avoided the first run's path issue, then hit keepout, wait, island removal, text lookup and page revision errors. It disclosed two silkscreen edge warnings and one over copper. C09 passed without a flagged error or DRC warning. The cost gap shrank from $0.361 to $0.145 on the same task.

## Remaining sessions

| ID | Calls / flagged | What survived |
|---|---:|---|
| K08 | 71 / 4 | Field logger passed with two silkscreen warnings. Layer query, layer shape, wait and label filter mistakes. |
| K10 | 79 / 7 | Room node passed. Copied files up, inspected and edited settings through the shell, tried two blocked via locations and used external scripts for silkscreen corrections. |
| K11 | 77 / 5 | Pump monitor nested. Board lookups came before footprints existed. Rebuilt at 26 and used the field table later. Regrade left one warning. |
| K12 | 58 / 5 | Room node passed. Dot path, via conflicts and schematic versus board field confusion. Used the export helper at 55. |
| K13 | 55 / 4 | Bench probe passed. Wrong drill and field interfaces, then a blocked route. Edited the board with Python and moved the project up at 51. |
| K14 | 44 / 2 | Pump monitor passed. Dot path and a custom symbol link failed. Reopened and relinked, then finished for $0.5663. |
| K15 | 75 / 9 | Door watch passed. Bad footprint and layer names, wait and undo mistakes, text search and via issues. Moved files up at 70. |
| K16 | 62 / 3 | Field logger passed with one silkscreen warning. Invalid undo and two failed edits to the same ID. |
| K17 | 25 / 2 | StickHub full reroute timed out. No result for the last two requests in the retained stream. |
| K18 | 37 / 8 | StickHub partial reroute timed out. Last request lacks a response. |
| K19 | 12 / 1 | Sonde passed with one warning. Summary only. |
| K20 | 31 / 4 | PIC programmer passed without DRC warnings. Summary only. |
| K33 | 39 / 0 | TinyTapeout review passed. Found 4 of 4 injected issues. Recorded precision 83%. Summary only. |
| K34 | 27 / 3 | Video review passed. Found 5 of 6. Recorded precision 33%. Summary only. |
| K35 | 30 / 3 | Video review passed. Found 4 of 4. Recorded precision 24%. Summary only. |
| K36 | 41 / 2 | Interrupted TinyTapeout review. Thirteen renders, a script exception and a bad location input. No grade. |
| C08 | 11 / 2 | Interrupted field logger. Library copy and empty class list errors. No grade. |
| C10 | 2 / 0 | Interrupted room node. Skill and initial shell inspection only. No grade. |
| K00 | 9 / 0 | Separate Sonde pilot passed. Excluded from every comparison. |

**StickHub was a separate real failure.** K17 tried routing, undo, cancellation and via fanout. Call 19 reported 58 routed out of 96 in that attempt. K18 call 12 reported 84 of 110. Later it discarded work, switched to a scratch copy and ran a job with 29 route results. These are intermediate attempts with different denominators. Neither transcript contains a `save: true` request. When the roughly 1,800-second limit hit, the original graded files still had 128 and 113 unconnected items. The system needs to retain the best checked candidate separately, with enough time for verification and explicit save. It cannot silently treat partial work as a finished route. No matched KiCad route or review completed.

## What to fix first

1. **Make the obvious creation path work.** Show a literal project filename and the resolved output directory before writing. Reject ambiguous dot paths before creating anything. Provide a way to create only the library tables the design needs, preserving custom entries. Test the three nested jobs and a project with existing tables.
2. **Return the usable command contract on exact lookup.** Keep broad searches short. Include nested field names, units, valid enums, and a read-modify-write example for a field or stackup. Point to the paired read command and validate the whole row in one reply. Test K04 and K02 without raw file parsing or successive guesses. Make the wait bounds and reference versus ID distinction explicit.
3. **Give Kelvin a worked workflow and shorter replies.** Show creation, parts, layer setup, placement, routing, fields, verification and output in one discoverable example. Return changed problems and a compact current summary by default, with full results available on demand. Avoid returning the same route twice. Preserve checks, their scope and every blocking error. Record how often the agent needs a second lookup or rereads the same state.
4. **Bound routing retries and preserve progress.** Surface the remaining time, best verified route and unsaved changes. Stop repeating equivalent attempts without improvement. Exercise both StickHub cases with offline fixtures. Never weaken clearance or connectivity rules to pass.
5. **Measure end to end.** Retain redacted successful call histories, count PDFs, distinguish protocol errors from returned validation failures, and record the project root before grading. Replay these specific failures offline first. Any future paid comparison needs fresh authorization, matched guidance, the same checks and the same jobs. Track total cost, passes, warnings and responses together.

The [A5 record](../plans/2026-12-09-release/done/A5.md) tested startup text and deferred the old versus new comparison. [A9b](../plans/2026-12-09-release/done/A9b.md) postponed higher-level placement commands for lack of transcripts. These runs show that batching is useful and that command discovery and completing a project still take too much work. They do not establish that a particular new placement command would close the gap.

## Evidence and limits

The private index covers all 7,011 lines of 30 retained event streams, 1,327 requests and 108 flagged results. Five requests lack a result. The five summary-only records account for another 139 calls and 11 flagged errors. Recorded tool and error counts agree with every available scored stream. The index uses request and response line numbers and omits prompts, source payloads and credentials. Operations identified from scripts describe intended calls, which can include unexecuted branches. The review used recorded outputs, grades, tool inputs and usage metadata. It did not independently inspect every rendered image or rebuild the boards. No new benchmark was started.
