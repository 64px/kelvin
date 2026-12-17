# Fewer decisions per finished Kelvin job

14 December 2026 · In integration · No benchmark authorization

See the [implementation record](../progress/agent-workflows-1214.md) for the Windows results and remaining checks. The acceptance criteria below describe the full target. The paid comparison stays on hold.

**Goal.** Given a design and an intent, get to a verified result with fewer model responses than guided KiCad. Count a job only if the files reopen and satisfy the task. An accurate refusal that preserves the user's work beats a fast, incorrect save.

**Recommendation.** Keep `open`, `search`, `do` and `render`. Let Kelvin handle deterministic work between real decisions. A model should choose a circuit, placement, permitted changes and acceptable tradeoffs. Kelvin can resolve names, preserve unrelated fields, validate inputs, continue a bounded route, check the result and deliver the exact saved revision. Where a choice affects intent, return that choice with the evidence needed to make it.

This takes the [December 13 diagnosis](2026-12-13-agent-workflows.md) into implementation. It supplements the [release criteria](2026-12-14-ship.md). All examples marked proposed describe future behavior. They are unsuitable for the installed guide until the executable passes them.

## What to build first

1. Start search, safe editing, verification and routing in parallel. Protect existing work and reproduce the slow paths. Prove that opening a draft, previewing, retrying and losing a connection cannot overwrite newer work.
2. Connect search to one complete edit. Start with “hide these two reference labels” on an existing board. Preserve every other field, return the check result and save on explicit request. Give a complete correction in one reply for a bad request. Prove it on a different project with a variant and a locked footprint.
3. Extend that contract to setup, library selection and batch edits. Use the same revision and effect rules for routing and check reporting.
4. Connect bounded routing, checked save, reopen and fabrication. Publish tested examples through the product itself. Measure with and without the guide offline.
5. Freeze a candidate only after independent grading. Use a separately approved, unseen paired run to decide whether the changes actually help a model.

### Evidence that changes the order

I regrouped the [stopped comparison](../progress/agent-efficiency-2026-12-13.md) by model response. Eight pairs contained seven distinct designs. The old builds, guide exposure and grading differ from today's candidate. Kelvin needed 370 model responses against 131 for KiCad. These observations locate friction. They cannot predict a new score.

| Question | Observation on the old runs | Consequence |
| --- | --- | --- |
| What happened after search? | 108 searches across 97 responses. The next response included another search 30 times and a failed request 19 times. 55 queries used semicolons. | Two responses included both. Test what search enables downstream. Neither proves search caused a failure. Measure success through the first verified action. |
| Can we just poll less? | Of 313 Kelvin `do` calls, two addressed a live job ID and one a retained result. | Fix long jobs for reliability. Put design effort into edit and check cycles first. |
| Is the router responsible for all the late cost? | From the first routing request up to the first fabrication request, 259 calls included 26 scripts naming autoroute, 81 naming DRC or ERC, and 40 renders. 33 calls failed. Categories overlap. | Separate routing, manual edits, inspection and verification. A script can do several at once. |
| Are errors expensive enough to matter? | 39 of 48 failed calls involved argument shapes, queries or object identity. K04 failed six times on one field edit. | Fix nested rows and the read-to-write path before writing more reference text. |
| Is a shorter reply always better? | Kelvin used fewer output tokens overall. After the first route, roughly 76% of its cached input reads remained. | Spend a few bytes to prevent a round trip. Remove repeated diagnostics only when the underlying facts are unchanged. |

Reproduction uses the old local `studio/trace-review/parsed.json` (SHA-256 `6f6922a3b77c58fc35e6d3e0909b61899e82e6d1cdd758314c83385b954abbfa`). Use `K01–K07,K09`, group requests by session and `turn` in `usage`, include responses with zero calls, and inspect the immediate successor of every response containing search. Count each successor at most once per category. Use `stats.py`'s `marks` and `splits` for the inclusive route and exclusive fab boundaries. Script mentions do not prove execution. No unseen tasks enter this analysis.

### What to keep

The working tree on `v02` over `12f238116` already contains exact help, improved project paths, stock library discovery, stacked pins, eight rule aliases, property lookup, error prioritization, compact routing reports, checked standalone saves, live fabrication parity and revised guidance. [Windows evidence](../progress/release-checks.md) records 31 offline checks on a specific build. It does not cover every surface or show a model using the new guide. Preserve the local diff separately from unrelated edits before coding. Do not benchmark a binary identified only by the base commit.

| Approach | Benefit | Limit | Decision |
| --- | --- | --- | --- |
| Improve examples only | Cheap, immediately available to existing clients | Cannot fix an unsafe retry, ambiguous save, stale result or missing API | Use after each contract works |
| Add a free-form design agent inside Kelvin | Fewer visible requests | Hides decisions, cost and partial side effects. Hard to reproduce or compare fairly | Reject |
| Add a small number of typed operations to the existing Rust engine and expose them through the JavaScript host and MCP | Existing permissions, Undo and validations remain enforceable. Scripts can compose deterministic operations | Requires agreement across standalone, attached and plugin surfaces | Adopt, starting with one edit and one route |

## The behavior an agent should see

The following are proposed wire examples. Preserve existing requests and human-readable errors. New records are additive. In strict clients, negotiate structured output through the existing format or capability mechanism before changing the shape. Never duplicate a whole result as text and JSON in the model's context.

**Existing board, one explicit edit.** An open project exposes a revision. A proposed narrow patch takes identities in the same form a read returns. The caller never reconstructs a whole field table to hide a label. The example assumes both labels are unlocked and visible.

```json
{
  "key": "hide-two-labels",
  "code": "return kelvin.apply('board.patch_fields', {changes:[{footprint:'pcb:R1',field:'Reference',shown:false},{footprint:'pcb:R2',field:'Reference',shown:false}]})",
  "save": true
}
```

A successful reply names both changed fields, current and persisted revisions, exact written paths, check scope and remaining issues. Applying the same edit again changes nothing. If R2 resolves twice, return both locations and an unambiguous selector. Nothing changes on R1. If the action succeeded but saving failed, report the unsaved changes and offer a save-only action after repair. Replaying the edit would be wrong.

**Bad input.** On a request containing an unknown key and a wrong type, return both. This proposed JSON illustrates the structured portion. A human sees the same information in short text.

```json
{
  "error": "bad_argument",
  "operation": "board.patch_fields",
  "effects": {"memory":"unchanged","disk":"unchanged","exports":"none"},
  "problems": [
    {"path":"changes[0].shown","got":"string","expected":"boolean","example":false},
    {"path":"changes[1].layerName","reason":"unknown_key","allowed":["footprint","field","shown"]}
  ],
  "total": 2,
  "next": {"tool":"search","args":{"query":"board.patch_fields"}}
}
```

The example is a type illustration. A correction never invents the user's value. A query to disambiguate an ID is preferable to telling an agent to search again. For a complete, safely reversible spelling correction return the corrected arguments for inspection. Never execute a guessed correction.

**New design.** The caller supplies parts, connectivity, placement and constraints. Build and inspect once. Route within that scope and budget. If requested, verify, persist, reopen and export. A conflict, change of rules outside the request or unresolved design decision interrupts the sequence. An offline script with all decisions supplied should finish two unrelated small boards in at most three successful foreground requests each, excluding transport polls counted separately. An actual model may need more. The model score includes every poll and mistake.

**Review only.** One project read plus one scoped review should return ranked evidence, relevant stable IDs and optional render coordinates. Opening a project never implies an edit. Review cannot trigger repair, approval, draft promotion, save or output generation.

## Implementation packages

Paths are relative to the repo. Line numbers refer to the local snapshot above. Suggested new names are intentionally scoped to a first implementation. For each package reproduce the failure first, prove the successful and refused paths on real disposable projects, break the target behavior once to prove its regression test catches it, then restore it.


### A. Search that leads to a correct action

**Start immediately.** Give search an independent acceptance test and carry it through every package. Someone who knows the exact API, someone who knows only KiCad terminology, and someone who describes the desired outcome should all reach the same operation.

- [ ] **A1. Measure what the current search actually enables.** Extend the existing 50 needs in `crates/engine/src/ax/search_needs.tsv` with a separate development set of 60 task descriptions. Use ten each for discovery and inspection, schematic, board, rules and libraries, routing and repair, and manufacturing. Include aliases, misspellings, plural forms, read vs change, “do not move” constraints, wrong editors and deliberately ambiguous requests. Keep the existing 42/50 top-three gate intact. Add 20 compound requests and 12 no-match or ambiguity controls. Label acceptable actions, prohibited effects and expected final states independently of the ranker. Reserve a separate paraphrase set written after the ranking rules freeze. Never use paid pilot prompts, boards, project names or solutions.
- [ ] **A2. Fix compound intent matching.** In `crates/engine/src/ax/reference.rs:114–135,164–215`, the ranker compares each intent to the entire query for its exact-name bonus. A bare exact name embedded in a multi-need request can lose that bonus. Unmatched intents disappear. Split once, compare each normalized clause against itself, retain order and associate a shared hit with every applicable clause. Keep the existing flat list and stable pagination for old clients. Show a clear “no match” for a missed clause. Reproduce with one exact command, one spoken request and one unknown term in the same query.
- [ ] **A3. Rank by what the user wants to do.** Test the current lexical ranker first. Compare exact name, field and action plus object coverage, documented KiCad terms, then partial text. Prefer a read for “show”, an edit for “change” and a workflow for “finish”. Keep manual routing distinct from batch routing, and footprint library fields distinct from placed board fields. Use editor context only to break ties. An explicitly requested other editor stays discoverable. Never recommend a write as the default answer to a read. Offer choices for ambiguity and one close spelling for a typo. Avoid embeddings, network access and board-specific scoring.
- [ ] **A4. Make the first result usable.** Extend `crates/ax/src/ax/mod.rs:497–534,583–682` and `crates/engine/src/ax/recipes.tsv`. Show one compact best action per intent before alternatives. For “hide R1's reference, leave the value”, show the field patch, the object type, the read to resolve ambiguity, what changes, and how to preview. For “show R1's reference”, lead with the read only. For “set drill size”, distinguish a board minimum, net class via and individual pad. Include all required nested keys, units, defaults with safety effects, replacement semantics and execution surface on exact lookup. Never clip a runnable example. A large result can page whole sections. A user asking for details should get details.
- [ ] **A5. Keep every entry point consistent.** Put operation metadata and paired reads beside the engine definitions, exposed through `crates/engine/src/ax/reference.rs:11–64`. Share with `crates/plugins/src/host.rs:759`, MCP exact help, shell help, `crates/plugins/kelvin.d.ts` and the installed skill. Today `read_of` in AX hand-codes pairs. Do not import AX into the engine or plugin host. Keep script-only helpers in the plugin layer and combine only at the surface. Exercise distinct query, command, plan-only and script-only names. Search for a legal action should never return an invocation the current surface cannot issue.

- [ ] **A6. Improve design and library search too.** Test `crates/engine/src/ax/find.rs`, `crates/engine/src/ax/library.rs:93–168` and `crates/plugins/src/reads.rs:106–202` separately from API search. A request for a part already on the board should return editable identities and sheet context. A request for a new component should show the resolved library, qualified part ID, pin or pad evidence, compatible footprint information when known and a reason for any uncertainty. Preserve project overrides. Never substitute a similarly named component silently. Test duplicate references on two sheets, a missing stock table, two similarly named packages with different pin counts and an exact project-local override. Return the smallest useful projection with a total and stable page boundary. Check that a second page has no omissions or duplicates.

**Proof.** Require every exact entry in the changed set to parse and every example to execute on a neutral fixture with the promised effect. Proposed targets on the 60 clear requests are ≥54 top-one, ≥58 top-three and ≥54 correct first executions without extra documentation. Score each clause on compounds, with every unknown acknowledged and no read leading to a mutation. Record rank, first correct operation, failed edits, second searches, calls to a verified outcome, elapsed time and bytes. Compare old vs new ranking with identical content, then old vs new examples with fixed ranking. Offline automation measures retrieval and executable examples. It cannot predict a model's choice. Track actual reformulations and downstream failures separately when authorized.

### B. One predictable read and write contract

- [ ] **B1. Build the field edit above.** Start in `crates/engine/src/core/pcb_footprint_fields.rs:29–68`, `pcb_footprint_fields_tests.rs` beside it and `crates/engine/src/core/commands.rs`. The existing replace command deliberately removes omitted rows. Keep its semantics. Add the narrow patch only for visibility first. Resolve every target once against the same project revision, preflight the whole list, preserve row identity and order, and use one existing commit and Undo boundary. Reject duplicate conflicting changes, ambiguous or locked targets and unknown keys before mutation. No implicit deletion, variant change or loss of files referenced by fields. Verify after save, fresh reopen and Undo on a copy.
- [ ] **B2. Use the same identities everywhere.** In `crates/engine/src/ax/edit.rs:46–79,143–177`, `crates/engine/src/ax/handles.rs` and `crates/plugins/src/reads.rs:106,202,364`, resolve explicit board and sheet selectors, UUIDs and handles consistently. A bare name works only if unique in the required scope. For multiple instances return precise qualified alternatives. Reject stale handles after project switches. For “text”, distinguish a reference field from board graphics and schematic text. Add a selector only when its result has an unambiguous meaning.
- [ ] **B3. Extend to setup.** For constraints, net classes, stackup and drill, zone properties, layers and symbol fields, record the read name, editable projection, units, locked properties, variant scope and patch vs replace behavior. Start with `crates/engine/src/core/setup.rs` and existing setup pages. Emit exact internal values alongside rounded display values where necessary. Read → unchanged write must preserve serialized data. Conflicting units are errors. Do not round an untouched value through display text. Test a four-layer board with a nondefault drill and inspect the saved board with an independent reader. Verify layers, dielectric thickness and electrical constraints separately.
- [ ] **B4. Compose existing operations.** In `crates/ax/src/do_tool/plan.rs:186–265`, distinguish one script transaction from mixed steps that can already leave earlier work applied. Validate independent shape and permission errors first. Report the actual failed step, group rollback, completed steps, skipped suffix and any external effects. If a script group cannot identify a step, name that group. Never imply every member failed independently. Use existing JavaScript variables to pass results between calls. A new workflow language adds no value here.

**Proof.** Re-run the K04-shaped case on unrelated footprints. Search once and edit once, with no raw file writes. On the two-target negative case, the first footprint, history and disk stay unchanged. Break identity resolution, mandatory-row retention and one unit conversion independently. Require each regression to fail.

### C. Every failure tells the agent how to proceed

- [ ] **C1. Keep structured data through the boundary.** Extend the existing `Fault` and `AxError` in `crates/engine/src/ax/error.rs:7–49` and the plugin `Failure` in `crates/plugins/src/error.rs:6–42`. Preserve current error names, text and tool error flags. Add a stable reason, operation, path, expected form, effects on memory, disk and output, and one safe next action or explicit stop reason. Standalone, attached, CLI and JavaScript must agree. Keep existing validation precedence where permissions restrict what can be disclosed.
- [ ] **C2. Report independent problems together.** `crates/engine/src/core/args.rs:103–126` returns the first unknown, missing or invalid argument. Collect independent failures in one pass, including nested row and plan indices. Suppress child errors under an invalid parent. Cap inline details at eight with total and a read-only detail handle. Never echo arbitrary code, full input files, credentials or unrelated project paths. A locally caught exception should expose the same fields to JavaScript. Count handled failures separately in offline telemetry without turning a recovered script into a failed job.
- [ ] **C3. Test every exit by remedy.** Invalid shape → show all bad paths and a valid shape. Missing object → runnable scoped lookup. Ambiguity → candidates. New violation → offending pair, location and relevant rule. Stale revision → reopen or inspect changes. Permission or approval required → identify who can decide and what would change. Busy → correct job and wait. Deadline → checked progress and safe continuation. Disk failure → exact completed effects and remaining safe retry. Internal fault → preserved draft status and diagnostic ID. For unknown effects state “unknown, inspect before retry”. Never infer safety from an error string.
- [ ] **C4. Make retries idempotent.** Reuse `crates/ax/src/do_keys.rs:95–184` and `crates/cli/src/surface.rs:239–336`. Same project, key and normalized request at the expected revision returns the prior outcome. A changed request, project or unexpected revision refuses. Never repeat an applied edit to retry an export. Explain when a session-local key has expired. A disconnected client must be able to inspect the actual outcome before choosing another mutation.

**Proof.** Every known fault class has a test for one valid next action or a justified stop. On single-cause recoverable development cases, target ≥90% solved in one corrected request. Include a scripted exception, a failed second plan group, an unwritable directory, a project change between check and save, and a lost response after persistence. Verify disk bytes and Undo history independently of the message.


### D. Verify the right thing once and report only what changed

- [ ] **D1. Establish what ran.** Instrument `crates/plugins/src/reads.rs:296`, `crates/engine/src/ax/check.rs:281–326,369–376,431–449,569–571`, `crates/engine/src/ax/saved.rs`, `crates/ax/src/do_tool.rs:110,421–485` and `crates/plugins/src/export/fab.rs:202–218,417` on disposable copies. Count actual engine runs, refill runs and cache hits independently of requests. The listing and identity paths configure parity and track reporting differently. Reproduce a stale schematic value, two violations on one track and a stale zone fill. Explain any differences by toggling one option at a time. Do not assume this explains every historical count mismatch.
- [ ] **D2. Define one check description.** Each check returns document and revision, saved or live input, DRC or ERC, full or regional scope, parity source, refill state, track reporting, footprint and library coverage, capped groups and unread inputs. Distinguish performed with zero, skipped, incomplete, failed and stale. Group design errors separately from missing dependencies and informational library warnings. Preserve priority across DRC and ERC. Show a specific location and affected objects first. A limited check cannot certify the full board.
- [ ] **D3. Separate comparison baselines.** Save policy always compares against the real saved files. An agent's next reply can show the delta since its last matching receipt. Include totals, new, resolved and remaining, plus current blockers even when unchanged. Identity uses rule, affected items and stable geometry where needed, with multiplicity. One removed short and one new short must never cancel by count. A changed scope resets the comparison. Page complete evidence through the existing retained-result path, without replaying edits. Old reports are labeled historical and cannot authorize a current write.
- [ ] **D4. Reuse conservatively.** First reuse within one request only. Reuse an immutable engine result across display formats when all inputs and requested coverage are identical. Reuse across requests only after proving invalidation for board, schematic sheets and variant, project rules, exclusions, library tables and contents, project identity, disk generation, refills, check options and engine version. Unknown dependencies force a miss. Recheck permissions on every retrieval. A saved baseline, a live draft and a freshly reopened artifact are separate inputs. Never reuse authorization. Revalidate the disk and revision under the save guard. Script-level checks required for control flow must still run at the requested point.
- [ ] **D5. Reduce context elsewhere.** Keep one canonical route summary per run in `crates/plugins/src/report.rs` and `crates/engine/src/core/pcb_route_report.rs:211–353`. Preserve distinct runs, explicit script results and stopped diagnostics. Prefer small pages for findings and local renders only when visual evidence helps. Reuse a render reference only for an identical revision, camera, layers, selection and overlay. Explicit requests for the image or full details still work. Avoid introducing a separate tool call just to decode an ordinary result.

**Proof.** Compare every verdict, identity and hold against cache-disabled execution, including a changed file between check and save and an Undo back to visually identical geometry. Repeated identical requests within one operation execute each required check once per distinct input and scope. Force a rules edit without a board edit. Dropping the rules dependency must fail the test. Report old and new work counts, bytes and time. If the evidence differs, keep the clearer reporting and disable reuse.

### E. Autonomous routing with a clear stopping rule

- [ ] **E1. Preserve intent.** At `crates/engine/src/core/pcb_route_contract.rs:68–138`, resolve the request into stable connection identities plus original nets, regions, pairs, limits, layer choices, keep and unlock masks, shove, width, voltage decisions, rule revision, overrides and mode. Use the existing planning and dry-run paths. Detect blocked or missing dependencies before consuming the search budget. Never widen from a scoped request to the entire board. A job ID waits, a report ID explains, a held run can be accepted, and a continuation resumes. Do not let one stand in for another.
- [ ] **E2. Bound the work.** In `crates/engine/src/core/job.rs:170–195`, reaching a deadline can set the reason while the explicit stop state remains running. `crates/engine/src/core/pcb_route_auto.rs:829–868` checks that state and clears failures on stop. Test the interaction with `crates/plugins/src/clock.rs:108–114` before assigning a crash cause. Use a monotonic outer deadline. Reserve measured time for required checking, refill, checkpoint publication and requested finalization. Derive a conservative reserve from repeated cold and warm fixture runs by size. If too little time remains, return the previous safe state. Never extend a caller's deadline. Polling affects reply timing only. Use a long wait within the known client timeout, up to 300 seconds. Keep a shorter option for clients that disconnect sooner.
- [ ] **E3. Improve only what is authorized.** First complete the requested normal route. Classify what remains into untried, attempted and blocked, with evidence such as a missing permitted layer, a locked obstacle, a width conflict or lack of time. If the caller opts in to retry, attempt at most one different bounded strategy for the eligible remainder in the first version. Use existing route variants or moved-part repair where applicable. Carry the same masks and constraints. No automatic shove escalation, global rip-up, rule changes, unlocking, new voltage decisions or placement changes. On no measurable gain return a concrete blocker or a legitimate design choice. Keep the previous candidate.
- [ ] **E4. Pick a safe candidate.** Require valid geometry, no new electrical violations, no protected changes and no regression in previously connected out-of-scope nets. Compare actual remaining endpoint connectivity, including both members of pairs, against the same base after refill. Do not accept a lower total obtained by losing another satisfied requirement. Among acceptable improvements prefer fewer remaining requested connections, then less original copper disturbed, then fewer vias and less added length. Report board-wide opens separately from requested counts. A clean partial result is still partial. Incomplete verification is never described as a completed route.
- [ ] **E5. Continue exactly.** Replace the hand-built list capped at 20 names in `crates/ax/src/do_tool/long.rs:23–54` with an opaque, project-bound continuation over the full remaining set. Bind to base, candidate, request, rules, access and expiry. Revalidate rather than relying on the token for authority. `board.autoroute_accept` in `crates/engine/src/core/pcb_route_auto_job.rs:176–231` handles held previews and selective acceptance. It does not by itself resume a timed-out applied route. Preserve the original preview or commit mode. Reject stale resumes and offer fresh planning. Return a valid next call only when it can make progress. Keep historical diagnostics readable under the same permissions even after a later edit invalidates continuation.

**Proposed partial reply**, with illustrative numbers rather than measurements.

```json
{
  "status": "partial",
  "reason": "time_limit",
  "requested": {"total": 42, "connected": 17, "failed": 2, "untried": 23},
  "board": {"opens_before": 68, "opens_after": 51},
  "checks": {"scope": "checked_prefix", "full_board": "pending"},
  "effects": {"memory":"unchanged","disk":"unchanged","draft":"available"},
  "next": {"tool":"do","args":{"code":"return kelvin.apply('board.autoroute',{continue_id:'c7'})"}}
}
```

**Proof.** Create a 42-connection fixture with more than 20 untried names, region locks, a pair and a protected rail. Use names containing quotes. Resume all eligible connections exactly once. Reject a changed rule, edited board, swapped project and weakened authority. Compare the best candidate against a deliberately worse second attempt. Run clean, congested, partial and infeasible controls, including ECC83, Sonde, PIC and StickHub copies. Compare final connectivity and DRC with the independent KiCad oracle, verify protected geometry and exact Undo, and retain failure reasons. Never optimize solely for number routed.

### F. Survive interruption without taking over the user's files

- [ ] **F1. Separate durable from in-memory progress.** `crates/engine/src/core/pcb_route_auto/checkpoint.rs:22–65` publishes checked prefixes in memory and skips single connections and repairs. `crates/cli/src/recovery.rs:62–91,126–155` can capture drafts after execution. Add host-owned persistence for a verified candidate, reusing the existing recovery store. Keep the engine independent of the CLI and app. Bind the candidate to the exact project, original disk hashes, unsaved starting state, route contract, verifier version and recovery generation. Preserve unrelated unsaved work. Publish atomically after successful validation. A failed write leaves the previous good draft intact. If the source cannot be reconstructed exactly, retain a diagnostic only.
- [ ] **F2. Define interruption outcomes.** Use `crates/cli/src/jobs.rs:114–162`, `crates/cli/src/mcp.rs` and the job state above. Distinguish a wait expiry, search budget, explicit finish, explicit discard, client cancellation, connection loss and process death. Preserve existing explicit discard semantics. Do not publish a draft from a preview or discarded job. Coordinate discard with any writer in flight. A timeout must not turn into permission to save. A single connection or repair can recover the last fully checked result or the untouched base, never a half-applied repair. Explain when no checkpoint exists.
- [ ] **F3. Offer inspection first.** `crates/cli/src/surface.rs:302–325` currently changes a recovery request into a checked save. Add a load-only mode through the same admission checks and teach it first. Keep the older boolean contract for compatible ordinary drafts only when safe. Route candidates always require explicit promotion before any save. Verify both history-backed offers in `crates/engine/src/vcs/recovery_offer.rs:216–244` and ordinary autosave files. If the original baseline is unknown or changed, allow inspection on a separate copy and refuse automatic replacement. Recheck on final save. Keep attached approval, undo history and standalone permissions intact.

**Proof.** Stop, discard, disconnect and terminate the child process before and after checkpoint publication. Restart with a fresh process, with history on and off. Try external edits before opening, after the offer and during persistence. Corrupt the newest draft, exhaust space and race a discard. Assert project bytes and previous valid drafts by hash. Only acknowledged durable work is promised after process death. Break the stale check and show the test detects the overwrite attempt.


### G. Finish the job without losing an approval or a file

- [ ] **G1. Make approval specific.** Some 19 of 28 old design save requests carried `accept: ["rules"]`. This does not establish whether each change was intentional. Show a canonical diff with old value, new value and affected project. Where the user already specified exact changes, allow a proposed `expected_rules` list only if the actual diff matches exactly and existing policy permits it. Otherwise require the normal decision bound to the current document, revision and diff. Preserve independent human approval in attached mode. Never grant an agent authority from a hash, infer approval from a route or suppress a new error. Test a second undeclared rule and a late app edit.
- [ ] **G2. Confirm persistence from bytes.** Add an opt-in `do` option for checked delivery using `crates/ax/src/do_tool/parse.rs:26–146`, `crates/ax/src/do_tool.rs:378–550`, `crates/cli/src/surface.rs:112–165,239–339` and `crates/plugins/src/export/fab.rs:417–554`. After an explicit successful save, open the saved project read-only in a distinct engine. Compare the written file manifest and design identity, including variant, with the expected result. Leave the user's active app and Undo stack alone. If the files changed, stop. Run requested plain or house export only on the verified reopened snapshot, within existing permissions. Do not add a general post-save script hook.
- [ ] **G3. Report partial outcomes exactly.** A refused save runs no delivery. A successful save followed by a failed reopen remains saved and unverified. A failed export leaves the earlier complete package untouched. Stage, validate copper, drills, BOM and placement, then publish. Return separate persistence, reopen, readiness and export results plus filenames, warnings and a content digest. A retry can request only the missing output for the same saved digest. Preserve the existing explicit draft-export path with unambiguous labeling. A draft package must never masquerade as delivery from disk.
- [ ] **G4. Check all surfaces.** On copies, compare standalone MCP, legacy and full tools, attached mode and direct CLI/plugin writes. Include `crates/app/src/shell/attach/do_tests.rs`, `crates/ax/src/autoroute.rs:138` and `crates/ax/src/plugin.rs`. Inventory deliberately different contracts. A path advertised as checked must enforce the guard. Direct user commands with different semantics need explicit documentation and must never appear as a way around a refusal. Run mixed-plan failures, held saves, baseline opens, newly introduced opens, stale schematics and a partial packaging failure. Record which conditions block save, which block release and which are warnings. The guide must match observed policy.

### H. Make the common path obvious, with or without the guide

- [ ] **H1. Start from the first response.** In `crates/ax/src/do_tool/text.rs:1–10`, `crates/ax/src/ax/shell.rs:433–515`, `crates/ax/src/ax/install.rs` and `crates/ax/src/do_tool/feedback.rs:5–48`, put the most useful action next to its trigger. For an empty project offer creation guidance. For an existing project show scope and available reads. For a failed edit lead with the blocking cause. For a stopped route distinguish wait, inspect and resume. For a completed task stop suggesting work. Do not recommend saving or routing on a read-only request. Never repeat the same hint after the user declines or it no longer applies.
- [ ] **H2. Publish short executable recipes.** Include create and connect, edit existing, review without writes, layer and rule setup, library lookup, simulation, time-bounded routing and repair, recovery and fabrication. Show selectors, units, minimal inputs, effects, the expected receipt and one failure branch. Teach when `kelvin.drc()` answers a different question. Remove redundant check calls only after D proves equivalent coverage. Avoid `discard: true` as a routine reopen instruction. Use one set of tested examples for search, skill and shell equivalents. Remove duplicate prose before expanding the always-on text.
- [ ] **H3. Cover review and manufacturing quality.** In `crates/engine/src/ax/review/mod.rs`, group evidence by cause and distinguish observations, inferences and unchecked areas. Calibrate against independently labeled positive and clean projects. In `crates/engine/src/core/pcb_tidy_silk.rs:33–76`, test free-space selection near graphics, vias, mask openings and irregular outlines, including mirrored, locked and hidden labels. Require a preview of moved and unresolved labels, one Undo and no newly introduced violations. Defer automatic movement when no safe position exists.
- [ ] **H4. Test what actually ships.** Open a clean user profile with only the installed package. Run the documented examples from the installed files and through MCP without loading the skill. Verify every advertised command, argument, return path, error hint and permission on the running product. Preserve limits in `xtask/checks/agent-text-hash.txt`. Refresh its pin with a reason in `docs/ax/text-changes.md` only after review. Validate older clients and avoid benchmarking a guide that users cannot obtain.

## Integration and proof

### Where each improvement should show up

| Agent task | Target on a known, fully specified offline fixture | Independent evidence |
| --- | --- | --- |
| Locate and edit an existing item | One search plus one edit from an open project. No follow-up lookup or manual table reconstruction | Exact diff, reopen, Undo |
| Diagnose a design | Open and review in two calls. Findings include actionable evidence without a second broad check | Compare against labeled defects and clean controls |
| Set up and place a part | One discovery request and one edit after the project is open, unless there is a real choice | Correct library source, package and pin mapping |
| Route and repair | One request to reach a checked result or an explained stop. At most one opt-in alternate attempt within the same budget | Independent connectivity, locks, DRC and retained candidate |
| Recover | Inspect without writing. Promote only by explicit decision | Restart, compare every affected hash and undo the recovery |
| Finish a new design | At most three foreground requests on each small reference task with decisions supplied | Grade the reopened board and generated package, including warnings |

These are development targets. Record real choices, polls, retries, elapsed time and all tool requests alongside them. A suppressed check, missing output, hidden alternate agent or bundled arbitrary shell script disqualifies a result. Do not penalize an agent for asking a necessary question.

### Work order and ownership

| Concurrent start | Owns | Join condition |
| --- | --- | --- |
| Search and guidance | A and H1–2, query set, baseline retrieval and help variants | B supplies operation definitions. C supplies fixes. H tests the installed result |
| API and edits | B, C and the first field example | First successful and refused edits survive independent reopen and Undo checks |
| Verification and output | D, G and H3 review | No scope disagreement is hidden and every documented save and delivery path survives faults |
| Routing and recovery | E, F and H3 silk controls | Scope-preserving resume, deterministic stop, actual process restart and protected-copper checks |
| Integration | Baseline measurements, shared `do` dispatcher and schemas, test rail, H4 and candidate freeze | All four paths pass together on one recorded build |

Freeze the revision and effects vocabulary first. Keep a single editor for the shared dispatcher and wire schema. Start tests and baselines for all tracks immediately. Integrate small, independently reversible changes. Land reporting before reuse, isolated recovery before automatic strategy retries, and verified reopen before delivery. An optimization that breaks proof stays off. The unaffected tracks continue.

### Offline acceptance matrix

Use the same disposable starting bytes on baseline and candidate. Add rows to `docs/audit/2026-12-12/replay.py` or a sibling runner when process control is needed. Keep the old cases. Each route and verification test gets a negative control. Record project hashes before, after and on reopen. Label warm and cold runs separately.

| Scenario | What to assert | What must make the check fail |
| --- | --- | --- |
| Search → edit | Spoken request finds the right operation, example runs, intended saved diff only | Remove the exact bonus from a compound request or swap query and write |
| Change one field | Preserve other rows, files, variant and selection. An invalid second target fails without a partial write | Drop an omitted row or mutate before resolving the second target |
| Review, setup, library and simulation | Independent expected findings, actual saved drill, stock and project resolution, expected waveform range | Disable a required check, mix mm and nm, shadow a library, omit the simulated output |
| Recover an error | All independent problems in one response, correct next action, honest effects | Return only the first bad field or report a partially applied plan as unchanged |
| Verify repeatedly | Identical detailed checks run once within scope. Changed inputs rerun. New blocker stays visible | Ignore a rule hash, substitute a regional check or hide an unresolved issue |
| Stop and continue | Exact remaining set, masks and evidence. No gain stops. An older better candidate survives | Truncate to 20, lose a lock or replace good progress with a worse attempt |
| Survive failure | Reopen a durable candidate after termination. No replacement on changed disk or lost permission | Ignore the disk hash or publish after discard |
| Deliver | Saved, reopened and exported content agree. Older package survives an induced export failure | Mix live and saved sheets, accept empty or stale output, or replace before validating |

**Batch commands for implementation.** Run inside the assigned Windows build seat in its configured Bash environment, with Blaze available, a private scratch directory and the usual seat lock. Use the candidate checkout, never the frozen pilot directory. These are future verification steps. No model is invoked.

```sh
set -eu
: "${CARGO_TARGET_DIR:?use the assigned seat}"
export KELVIN_OFFLINE=1 KICAD_CLI=D:/KiCad/bin/kicad-cli.exe
blaze check --workspace --all-targets --locked
blaze test -p kelvin-engine --lib -- offline:: ax:: pcb_footprint_fields route_command_tests pcb_tidy_silk
blaze test -p kelvin-ax -p kelvin-cli -p kelvin-plugins --locked
blaze test -p kelvin-app --bin kelvin-app -- shell::attach
blaze test -p xtask -- bench_agent
blaze build --locked -p kelvin-cli -p xtask
bin="$CARGO_TARGET_DIR/debug"
"$bin/xtask.exe" agent-text --kelvin "$bin/kelvin.exe"
python docs/audit/2026-12-12/replay.py --kelvin "$bin/kelvin.exe" \
  --xtask "$bin/xtask.exe" --stickhub D:/kelvin/ref/kicad/demos/stickhub --agent-workflows
for gate in comments test-bar dead-pub file-size dup-fn swallow kicad-cli-check network-check
do
  "$bin/xtask.exe" "$gate"
done
```

Record selected, executed, passed, failed and ignored counts. Zero matched tests is a failure. Run new tests by full name if outside these filters. Run the [routing controls](../progress/router-integration.md) and the [platform checks](../progress/release-checks.md) separately, including real attached sessions, actual fault injection, and independent KiCad checks on copies. A working CLI cannot certify an installed app. Keep the release hold until the separate shipping criteria are met.

### How to judge improvement

1. **Correctness first.** Any overwrite, false “saved”, wrong revision export, new short, lost protected connection or approval bypass blocks promotion. Compare warnings, opens, incomplete checks, ERC, DRC, assembly artifacts and review precision and recall. For the labeled review set target ≥90% precision and recall and zero missed critical findings. Record actual sample sizes and every miss.
2. **Measure the whole task.** From first request to independently verified result, count model responses, parallel tool requests, searches, corrected calls, caught errors, checks by scope, renders, waits, timeouts, wall time, cache reads, output tokens and total spend. Keep failed runs in totals. Report total spend divided by verified completions, undefined at zero completions. Offline, also sum each reply's bytes times the number of subsequent response groups. This estimates repeated context exposure only. Never call it tokens or money.
3. **Check each improvement independently.** Compare search ranking with constant examples, examples with constant ranking, and the full path. Run cache on and off, routing continuation on and off, and errors with and without structured remedies. Keep the same scripts and fixtures except the feature being measured. Report slower cases and regressions per family. Do not hide a weaker review or setup result inside a faster design average.
4. **Use unseen tasks fairly.** Keep the [existing eight-pair pilot](../progress/paired-1214.md) sealed. It is pinned to an earlier build. My recommendation is to save the spend, freeze the new candidate after offline proof and generate a fresh set at that time. Never silently swap binaries or reuse observed tasks as unseen. Equal model, effort, budgets, time, libraries, task text, starting files, guide notice and graded outputs. Use the normal product guides and separate isolated workspaces with no access to keys, sibling outputs or prior transcripts. Counterbalance order. Preserve every transcript and grade blinded to tool identity. Require fresh approval before any paid run.
5. **Decide what the result supports.** An eight-pair run is diagnostic. Proposed stretch goals are fewer responses and calls than guided KiCad, at least as many clean completions, no worse warning burden and ≥25% lower cost per verified completion. A pilot win is insufficient for a public claim. Follow `xtask/src/bench_agent/claim.rs:9–11,146–178` and [the benchmark protocol](../ax/bench-agent.md) for the larger comparison. The current floor is 12 eligible pairs in each of at least three families, with the exact non-inferiority test on clean completions. Meeting the sample floor alone proves nothing. Publish measured efficiency intervals and withhold a superiority claim if the evidence is inconclusive.

## Design review decisions

Claude Fable 5.2 proposed binding approval to the expected diff, combining checked save with reopened delivery, and measuring the cost of repeated context. Gemini 4 Neon traced stop handling, verification scope, routing masks and checkpoint durability. I checked the current code and regrouped the retained responses, then reconciled the proposals.

- Search starts with the other work. Its value includes mistakes and follow-up calls prevented. Preserve useful details even when an individual answer grows.
- Use client-aware waits. Changing every wait to 300 seconds can exceed client deadlines. The design traces showed few live polls.
- Keep historical reports readable and separately invalidate all operations that would apply them. A report ID never authorizes a continuation.
- Measure actual verification passes before promising savings. Scope differences are visible in source. The precise contribution of each option to the old error counts remains unproven.
- Retain deliberate choices about circuit intent and permissions. Kelvin should take responsibility for deterministic mechanics and accurate state reporting. No benchmark-specific paths.

