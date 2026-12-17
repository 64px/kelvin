# Token efficiency of the agent entry points (Opus, 2026-12-16)

**Verdict.** Kelvin's token premium comes from extra model responses. Bytes per reply matter less. In the [16 December pilot](../../progress/access-pilot-1216.md), Kelvin's sessions without cache reads totalled 271,733 tokens against KiCad's 284,733, and Kelvin wrote 45,207 output tokens against 80,756. The whole excess was cache reads: 80 responses against 46, each re-reading the whole conversation. On the field logger the last five responses each re-read about 134,000 tokens. Every fix below is ranked by how many responses it removes first, and by turn-weighted bytes second.

Fix these first:

1. **Put the contract in the error** (T-01). 18 of 73 failed `do` calls were followed by a lookup turn (12 `search`, 6 `kelvin.help`). The error already knows the operation and the bad argument.
2. **Look in the same call** (T-02). 65 of 102 renders came in the response after a `do`, as a separate turn to see the edit. `render {changes:true}` was never used.
3. **Say session state once** (T-03). Unchanged `verify` rows, `unsaved`, `rules_changed`, `next` and `hint` lines repeat in reply after reply: 5.2 MB turn-weighted, about 3% of cache reads.
4. **Clamp time and size knobs instead of refusing** (T-04). `do {wait: 600}` is refused at `crates/ax/src/do_tool/long.rs:3-10`, although `crates/cli/src/jobs.rs:19-21` would clamp the same value. Four turns were lost to this.
5. **Add a bounded improve loop to the script API** (T-09). The costly late phases (labels, silkscreen, repairs) are trial-and-look cycles that the model runs one response at a time. `kelvin.attempt` (`crates/plugins/src/prelude.js:192-209`) already provides the rollback. A loop on top of it removes the responses between tries.

Before shipping any of these, run measurement step M-0 on the 16 December archive. My numbers come from older transcripts (below), and several reply shapes have changed since.

## The cost model used for ranking

For one session, cache reads are the sum of the context over all responses. A reply of `b` bytes returned at response `k` of `T` is re-read `T - k - 1` times. Its cost is about `b × (T - k - 1) / 4` tokens. A removed response saves the whole context at that point.

| Quantity | Value | Source |
| --- | ---: | --- |
| Mean context per response, 16 design sessions of 13 December | 58,700 tokens | 43,063,773 cache reads over 734 responses |
| Mean context per response, field logger of 16 December | 78,800 tokens | 4,020,495 cache reads over 51 responses |
| Context per response in the last field-logger phase | 134,400 tokens | 672,239 over 5 responses |
| Break-even: 1 late response | ≈ 540 KB turn-weighted | 134,400 × 4 bytes |
| Break-even: 100 B of startup text | 1 saved response in ≈ 1 of 60 sessions | 100 B × 51 responses ÷ 4 ≈ 1,300 tokens per session |

Two consequences follow:

- A change that removes one late response per session is worth trimming about 1 KB from each of 20 mid-session replies.
- Startup text is cheap compared with a turn. The 4,700-byte budget in [text-budget.md](../../ax/text-budget.md) is a policy limit, not a cost optimum. A short line that prevents a common first-turn lookup or error pays for itself when roughly 1 session in 60 needs it. Prove this with the negative control in T-10 before raising the budget.

## What I measured

The only local Kelvin transcripts are the 16 design sessions of the 13 December run, built from `b59a32e3c`. They are in `~/kelvin-build/release-exec/studio/trace-review/raw/main/kelvin/design-*/transcript.jsonl`. The 16 December transcripts are on the PC in `D:/kelvin/bench-runs/access-four-1216` (M-0). The script is in the appendix. It reads transcripts only and runs nothing.

| Measure, 16 sessions, build b59a32e3c | Value |
| --- | ---: |
| Model responses | 734 |
| Tool results | 1,055 (604 do, 225 search, 113 Bash, 102 render, 10 open, 1 Grep) |
| Cache reads | 43,063,773 tokens |
| Turn-weighted tool bytes (reply and request bytes × later responses) | 51.9 MB |
| `do` replies | 56.1% |
| `search` replies | 17.5% |
| `do` requests (script code) | 14.4% |
| Bash replies | 8.0% |
| Inline images, turn-weighted, at width × height ÷ 750 tokens | ≈ 1.68 M tokens, 3.9% of cache reads |
| Renders at size 1000, the maximum | 76 of 102 |
| Renders in the response right after a `do` | 65 |
| Renders with `changes: true` | 0 |
| Failed `do` calls | 73: 65 single, 7 pairs, 1 run of 6 |
| Next call after a failed `do` | 47 `do`, 12 `search`, 6 `do` calling `kelvin.help`, 6 `render`, 2 Bash |
| Near-identical retries (similarity > 0.6) | 42, resending 26,662 B of code of which 3,097 B were new |
| Script code shared with the previous script (blocks of 40 B or more) | 60,246 of 269,359 B |
| `verify` rows repeated from the previous reply | 93 of 512, 1.85 MB turn-weighted |
| `next` / `unsaved` / `rules_changed` / `hint` lines, turn-weighted | 1.43 / 0.85 / 0.75 / 0.30 MB |
| Replies cut for size | 40. One was followed by a page read and 31 by a new `do`. |
| Escaped JSON inside strings in `do` replies | 52 KB of 1,156 KB |
| Largest Bash replies | Raw `.kicad_mod` reads for RF-module keepouts (14.3, 7.1, 6.2, 4.1 KB). BOM and CPL printed with `cat` (about 3 KB each, at least 5 times). |

The tree has changed since that build. Exact-name search, per-field selection, `job` with `select`, `since_previous`, the warning shrink and `REPLY_ROUTE_ROWS = 3` all landed later, so treat every saving below as an upper bound. On 16 December the field logger made only 4 searches, so discovery is no longer the main cost. The pattern that remains is many responses on late, large contexts.

## Recommendations

Each item names the code, the change, the expected effect and its method, the safety constraint and a negative control. "Responses" means model turns removed. The percentages are the share of the 43.06 M cache reads of 13 December, used as upper bounds.

### P1: remove turns, low risk

**T-01. Put the contract in the first error, and list every problem in a call list.**
- Code: an argument failure points at another turn. See `crates/plugins/src/host.rs:177-197` (`unreadable`: "kelvin.help(...) describes each argument"), `host.rs:341` (`detail.next = kelvin.help(...)`), `crates/engine/src/ax/error.rs:117` and `crates/ax/src/ax/mod.rs:439-440` ("search lists the arguments" plus a `search` hint). `kelvin.apply` with a list (`prelude.js:128-139`) stops at the first bad call, so `calls[0]` errors surface one per turn. `check_plan` (`do_tool/plan.rs:89-121`) checks names only.
- Change:
  1. On the first argument failure of an operation in a session, put the failing argument's entry in the error: type, unit, enum, default and the operation's example. Cap it at 600 B. On a second failure of the same operation, give the full `kelvin.help` text, capped at 1.5 KB. Keep a per-session set in `Keys`, cleared by `leave_project`.
  2. Before applying a list, parse every call's arguments through the registry and throw one error that lists up to 8 problems. Valid input runs as before.
- Effect: up to 18 lookup responses (≈ 1.06 M tokens, 2.5%). The 7 pairs and the run of 6 shrink toward one retry each (≈ 0.5 M tokens).
- Safety: text only. Never apply a corrected name, unit or value automatically. That keeps the rule the simulator probes already follow.
- Negative control: successful replies stay byte-identical. A repeated failure of the same operation does not repeat the 600 B block. Unknown names keep their current suggestions, and a list with one bad call applies nothing.

**T-04. Clamp waiting and presentation knobs. Refuse only meaningful arguments.**
- Code: `do_tool/long.rs:3-10` refuses `wait` outside 1-300 and `limit` outside 1-900. `cli/src/jobs.rs:19-21` clamps `wait` to the same range. Four refusals cost four turns ("wait is seconds from 1 to 300, not 600").
- Change: clamp `wait`, search `limit`, render `size` and `per_rule`/`samples`. Echo the effect as `clamped: {wait: 300}`. Refuse wrong types as before. Clamp `limit` (a run time) down only, and report it.
- Effect: 4 responses (0.5%), and it removes a class of errors.
- Safety: clamping never extends a run beyond its bound and never touches design data.
- Negative control: `wait: "x"` and `wait: -1` are still refused. A value inside the range produces the same reply bytes.

**T-03. Say unchanged session state once.**
- Code: on every applied, unsaved `do`, the reply repeats:
  - `unsaved` (`do_tool.rs:561`) and `save_advice` (`do_tool.rs:556`);
  - `rules_changed`, copied into every verdict (`do_tool.rs:416`);
  - the `scope`, `coverage`, `revision` and `library_checks` copies (`do_tool/receipt.rs:17-21`);
  - the same `next` render hint;
  - the history-off notice (`ax/mod.rs:873`).

  `receipt.rs:41-55` already hides unchanged warning spots, but only when every rule row is unchanged, and never for errors.
- Change:
  1. Keep the last reply's values for these keys in `Keys`. Omit an unchanged key and add `same: ["unsaved","rules_changed",...]`.
  2. For `verify`, keep `errors` and `warnings` as `[before, after]`. Show spots only for rows that are new or changed since the previous reply. Put the full report in the kept result, as the warning path already does.
- Effect: ≤ 5.2 MB turn-weighted, about 1.3 M tokens (3%).
- Safety:
  - Never omit anything from a reply that saves, blocks or refuses. `persisted`, `blocked`, `saved`, `rule_diff`, `rule_id` and holds always appear in full.
  - Never hide a new error spot.
  - After `open`, `undo`, save, project switch or a new MCP session, the next reply says everything.
  - The save gate reads internal state, never the reply.
- Negative control:
  - A change in the set of unsaved files prints the full `unsaved` line.
  - Making one error and then fixing it shows `better` on the next reply.
  - A replay of the `agent_paths.py` and `reuse.py` assertions passes unchanged.

### P1: remove turns, medium risk

**T-02. Edit and look in one call.**
- Code: `do` already carries images (`Answer.png_base64`, `do_tool.rs:348,571`, plan merge `plan.rs:238`). The picture code has a change crop (`ax/picture.rs:220`). It uses `MAX_SIZE` = 1000 when `changes` is set, but no session used it.
- Change: add `look` to `do`, as `true` or `{size, layers, view}`. After an applied edit, attach the change-cropped render of the new revision at a default of 640 px. Skip it when nothing was applied, and say `look: "nothing changed"`. Add `look` to `TAKES` (`do_tool/parse.rs:27`) and the schema. The startup budget has about 225 B of room. Mention it in the `do` description, not in the instructions.
- Effect: 65 look-after-edit responses. If half disappear, that is ≈ 1.9 M tokens (4.4%). At 640 px each image is about 546 tokens, against 1,333 at 1000.
- Safety: rendering is read-only. The picture must carry the reply's `revision`, and a failed render must not fail the edit. Report it as `look_failed`.
- Negative control:
  - A `do` without `look` returns no image and identical bytes.
  - `look` on a preview or a refused edit attaches no image.
  - The image revision equals the reply revision.
  - Judge a dense-board crop by eye at 640 px for legibility of references (design bar).

### P2: shrink what every session pays for

**T-05. Show keepouts and rule areas in `kelvin.lib.footprint`.**
- Code: `FootprintCard` (`crates/engine/src/ax/library.rs:88-103`) has pads, size, courtyard size, notes and models. It has no zones or rule areas (`library.rs:337-347`). The four largest Bash replies were agents reading stock RF-module s-expressions for those keepouts.
- Change: add `keepouts: [{layers, box_mm, forbids}]`, capped at 8, from the footprint's existing zone data.
- Effect: removes raw reads of 4-14 KB each early in design sessions, and their turns.
- Safety: read-only, from parsed data. No file output changes.
- Negative control: a card for a footprint without zones is byte-identical (the field is skipped when empty). Check the ESP32-C6-MINI-1 keepout box against the `.kicad_mod` by hand.

**T-06. Put BOM and position-file coverage in the fab check.**
- Code: `crates/plugins/src/export/fab_check.rs` reads Gerbers and drills but not `bom.csv` or `cpl.csv`. Agents printed both with `cat` after delivery. On 16 December, "Prepare and verify delivery" took 5 responses on the largest context of the session.
- Change: in the compact check, report the BOM line count, the CPL row count, and the references on the board that are missing from the CPL. Exclude what the design excludes from position files or marks DNP. Cap names at 8 and give the full list in the kept result.
- Effect: one `cat` turn per delivery, on the most expensive context.
- Safety: a read-only check. It must say which file it read and never declare assembly correct.
- Negative control: a matching delivery adds under 120 B. Deleting one CPL row in a scratch copy names that reference and exits 5.

**T-07. Cap uncropped images at 800 px.**
- Code: `ax/picture.rs:34-36` (`DEFAULT_SIZE` 800, `MAX_SIZE` 1000, `MAX_SAVE_SIZE` 2400). 76 of 102 requests asked for 1000.
- Change: without `box`, `focus`, `of`, `violation` or `finding`, clamp the inline image to 800 and say `clamped: {size: 800}` (T-04 policy). Cropped requests and saved files keep their sizes.
- Effect: ≤ 0.6 M tokens (1.4%).
- Safety: saved PNGs are unchanged. The reply says that it clamped.
- Negative control: a cropped `size: 1000` render is unchanged. This is a taste call on legibility, so judge the snapshots by eye before shipping.

**T-08. Show JSON that a script returned as a string as data.**
- Code: `prelude.js:49-60`. Agents return or log `JSON.stringify(...)`, which arrives as escaped text (52 KB of `do` replies) and escapes `cut_to` (`crates/plugins/src/report.rs:146`).
- Change: when a returned or logged string parses as a JSON object or array, render it as TOON. Keep the original string in the kept result.
- Effect: about 15-25% of those bytes, plus cuts that work.
- Safety: display only. `job` and `select` return the original.
- Negative control: a string that is not JSON, or JSON that is a scalar, is unchanged.

### P3: higher-level loops, highest potential, needs design review

**T-09. `kelvin.improve({step, score, max, seconds})`: a bounded keep-if-better loop.**
- Why: on 16 December, labels took 7 responses (809,562 cache reads) with three Undos, and the copper zones took 5. On 13 December, K01 calls 40-53 repaired vias, tracks and labels one turn at a time. KiCad's agent runs such loops inside one Python program (26 calls against 65).
- Code: `kelvin.attempt` (`prelude.js:192-209`) and the host's `mark`, `rewind` and `release` already roll back a step. `kelvin.drc.local` (`prelude.js:468`) gives a cheap scoped score.
- Contract:
  - `step(i)` edits.
  - `score()` returns a number and must not edit. Enforce this by running it inside a mark and refusing when the diff is not empty.
  - A step is kept only when the score strictly drops.
  - The loop stops at `max` (≤ 20), at `seconds` (≤ the `do` limit) or at the first step that does not improve.
  - It returns `{kept, tried, scores, final}` in ≤ 400 B.
- Safety:
  - A non-improving step leaves the design unchanged.
  - Inside `step`, refuse rule, setting, net-class, stackup and library-table commands, so a score cannot improve by weakening rules.
  - Save stays a separate gate with the usual holds.
  - Undo covers the kept steps.
- Negative control:
  - A step that worsens the score leaves the board file hash unchanged after save.
  - A `score` that edits is refused.
  - A `step` that calls `net_classes.set` is refused.
  - A 20-step loop stops within `seconds`.
- Measure: offline replays of the label and via-repair sequences from K01 and the 16 December field logger, comparing responses and DRC end state. No claim of savings until a paid run with fresh approval.

**T-10. Test the startup break-even.**
- The cost model favours one line in `do_tool/text.rs` BODY when it prevents a first-turn lookup in many sessions. In the 13 December corpus, every design session looked up `kelvin.build` (19 searches in 16 sessions).
- Proposal: one `kelvin.build` spec example of about 150 B, and the T-02 `look` key.
- Negative control: simulation and fabrication sessions pay about 150 B × responses. Check that their first-response bytes rise by no more than that, and that `agent-text`, the hash and `text-changes.md` are updated.

**T-11. Session helpers for repeated code.** A further 22% of script code repeats blocks from the previous script, about 15,000 output tokens in 16 sessions plus re-reads. A `do {define: {name: code}}` store for the session, cleared on project switch and listed when defined, would let later scripts call `kelvin.my.name()`. The value is modest and it adds API surface. Build it only if M-0 shows repetition above 20% on the 16 December transcripts.

**T-12. Autoroute failure rows.** `pcb_route_fix.rs:67,71` and `pcb_route_report.rs:107` write reasons that only say no information exists ("no rule for this case", "the search identified no single obstacle"). On 13 December they repeated 74, 17 and 15 times, and identical `why` texts repeated 62 times. `REPLY_ROUTE_ROWS = 3` (`report.rs:16`) has since capped the rows in a reply. What is left: in the reply only, omit reasons that state an absence, and group rows that share a `why`. The `board.autoroute_failed` query already allows rows to lose optional keys (`query_returns.rs:35`) and stays unchanged. Low value now.

### Do not do

| Idea | Why not |
| --- | --- |
| Lower `REPLY_RESULT_BYTES` (6,000 B, `report.rs:23`) | 31 of 40 cut replies were followed by a new `do` to filter. Cutting more adds turns. |
| A search reply cache | 4 exact duplicate queries in 225 searches. |
| Shorter stock `kelvin pcb/sch` CLI output | These ports must match `kicad-cli` byte for byte. |
| Token-motivated changes to IPC replies | The KiCad messages are ports, and no agent reads protobuf replies directly. M-PY-05 and M-PY-13 cut round trips, not tokens. |
| Reading the result through the reply alone | The save gate and holds read engine state. Keep it so. Every item above changes only what the reply shows. |

## Surfaces not covered above

- **Python (`crates/api/python/pcbnew`).** Agent tokens arrive through Bash stdout. Warnings print once (`_host.py:15`). No local transcript shows an agent using the shim, so nothing here is measured. M-0 should count traceback lines from pcbnew-internal frames in any Python run. Propose trimming only if they exceed 10 lines in the median, and record it in `docs/deviations.md` if the orchestrator counts it as one.
- **IPC.** Not an agent token surface. No change.
- **MCP.** The four default tools fit the startup budget. `--full-tools` (682 tools) is K-MCP-01 and stays a decision for the orchestrator.
- **Discovery.** Exact-name contracts and needs separated by `;` are in the tree. T-01 removes most lookup turns that remain. Do not add search rows to save tokens.

## Measurements

**M-0, before any change.** Run the appendix script on `D:/kelvin/bench-runs/access-four-1216` and on the 13 December corpus. Report every row of the measurement table for each pilot. The 13 December numbers in this file are the baseline for that run. If T-02, T-03 or T-04 measures under 1% on the 16 December transcripts, demote it.

**M-1, offline, per change.** Extend `docs/audit/2026-12-14/context_cost.py` `traffic()` with per-key attribution and image tokens, and replay `agent_paths.py`, `reuse.py` and `workflows.py` before and after. Report the following:
- cumulative bytes;
- largest reply;
- first-response bytes;
- replay assertions passed.

A change ships only when its assertions pass and the first-response bytes stay within budget.

**M-2, later, paid.** Only with fresh approval: run the four families of 16 December, the same guides and jobs, and both arms. Report responses, cache reads, output, errors and passes together. One run per family cannot show a trend. Say so.

## Safety constraints for every item

- Reply shaping is display only. Kept results, `job`, `select` and the gate keep full data.
- A reply that saves, blocks, refuses or reports a new error is never abbreviated.
- No suggestion is ever applied automatically.
- Loops are bounded in steps and time, roll back steps that do not improve and cannot edit rules or settings. Save stays separate.
- Clamping applies only to wait, time and presentation knobs, and is always echoed.
- No change touches ported behaviour, files Kelvin writes or `kicad-cli`-compatible output.
- Startup text changes go through `cargo xtask agent-text` with a reason in `docs/ax/text-changes.md`.

## Limits

- I used source on branch `v02` with the uncommitted tree as of 16 December 2026, the progress and audit files named in the task, and the 16 local transcripts of 13 December. No build, binary, network call, agent or paid run was used.
- The transcripts predate many fixes, and the percentages are upper bounds for that build.
- The token estimates use 4 bytes per token for text and width × height ÷ 750 for images. The turn weights use response order, not exact cache boundaries.
- The appendix similarity and error heuristics (a reply that starts with `error`, `{"error` or `do:`, and a similarity ratio of 0.6) can misclassify a few calls.

## Appendix: the measurement script

```python
# python3 -I tokens.py DIR... ; DIR holds */transcript.jsonl (Claude Code stream-json)
# The table above used only the 16 design-* folders. Pointed at the whole kelvin/ folder, the
# three route sessions are added, giving 777 responses, 54.5 MB weighted and 1.82 M image tokens.
import json, glob, os, re, sys, collections, difflib
W, B = collections.Counter(), collections.Counter()
after, img, responses = collections.Counter(), 0.0, 0
for root in sys.argv[1:]:
    for p in sorted(glob.glob(os.path.join(root, '*/transcript.jsonl'))):
        rows = [json.loads(l) for l in open(p, encoding='utf-8')]
        ids, uses, seq = {}, {}, []
        for d in rows:
            if d.get('type') == 'assistant':
                mid = d['message'].get('id'); ids.setdefault(mid, len(ids))
                for c in d['message'].get('content', []):
                    if c.get('type') == 'tool_use':
                        uses[c['id']] = (c['name'].split('__')[-1], c['input'], ids[mid])
        T = len(ids); responses += T
        for d in rows:
            if d.get('type') != 'user' or not isinstance(d['message']['content'], list): continue
            for c in d['message']['content']:
                if c.get('type') != 'tool_result': continue
                name, inp, t = uses.get(c['tool_use_id'], ('?', {}, 0)); rest = max(T - t - 1, 0)
                body = c['content'] if isinstance(c['content'], list) else [{'type': 'text', 'text': c['content'] or ''}]
                text = ''.join(x.get('text', '') for x in body if x.get('type') == 'text')
                W[name + ':reply'] += len(text) * rest; W[name + ':request'] += len(json.dumps(inp)) * rest
                if name == 'render': img += min(int(inp.get('size') or 800), 1568) ** 2 / 750 * rest
                failed = bool(c.get('is_error')) or text.lstrip().startswith(('{"error', 'error', 'do:'))
                if name == 'do':
                    for key in ('verify', 'next', 'unsaved', 'hint', 'result', 'autoroute'):
                        for m in re.finditer(r'^%s\b.*(?:\n  .*)*' % key, text, re.M): B[key] += len(m.group(0)) * rest
                seq.append((name, failed))
        for (a, fa), (b, _) in zip(seq, seq[1:]):
            if a == 'do' and fa: after[b] += 1
total = sum(W.values())
print('responses', responses, 'weighted bytes', total, 'image tokens', int(img))
for k, v in W.most_common(): print(f'{k:16} {v / total:6.1%}')
print('do reply keys, weighted bytes', dict(B)); print('next call after a failed do', dict(after))
```
