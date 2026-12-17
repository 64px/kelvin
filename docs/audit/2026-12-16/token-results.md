# Kelvin agent token use, 16 December 2026

The last paid pilot established a speed advantage and a token deficit. The current changes reduce the text sent for repeated edits and let the agent finish several workflows in fewer requests. The change in end-to-end Sonnet usage is unknown.

## What cost the tokens

[Four paired Sonnet 5.5 tasks](../../progress/access-pilot-1216.md) passed on both tools. Kelvin took 923.2 seconds and KiCad took 1,846.8. Kelvin used more tokens and calls in every pair. Reported costs were $1.8017 and $1.8132. The differences in time and cost compare products on these four tasks. They do not isolate the effect of any Kelvin change.

| Quantity | Kelvin | KiCad |
| --- | ---: | ---: |
| Model responses | 80 | 46 |
| Tool calls | 109 | 51 |
| Tool errors | 11 | 4 |
| Cache reads | 4,746,134 | 2,187,839 |
| All other tokens | 271,733 | 284,733 |
| Output tokens, included above | 45,207 | 80,756 |
| Total | 5,017,867 | 2,472,572 |

The field logger alone contributed 2,445,510 of the 2,545,295 excess tokens. Seven late label-adjustment responses reread 809,562 tokens. [Gemini 4 Neon](neon-tokens.md) traced the repeated steps across the interfaces. [Opus 5.5](opus-tokens.md) independently identified repeated checks, lookup after errors and separate render turns. Its December 13 estimates describe older behavior.

I applied the Opus exposure calculation to the four archived December 16 Kelvin transcripts. Of 6,852,937 characters weighted by subsequent responses, 62.4% came from `do` replies, 20.2% from file reads, 8.6% from `do` requests, 3.7% from search replies and 3.5% from shell replies. This approximation counts repeated exposure to text. Image costs and provider billing need separate measurement.

## Changes and evidence

| Area | What changed | Evidence and limits |
| --- | --- | --- |
| Design and routing | `kelvin.tryLabels` tests up to eight layouts of up to 64 silkscreen labels each. Silkscreen cleanup considers additional placements and DRC findings. | An overlapping pair failed clearance, the next layout passed, preview left zero texts, apply left two, one Undo removed both. All 13 cleanup tests passed. This covers new labels and reference cleanup. It does not automatically optimize every existing graphic or reroute a board. |
| Edit and render | `look:"R1"` or `look:true` returns a picture with a successful edit. Explicit side and matching layers can be combined. Part creation can skip its picture. | Inspected the 640 px R1 crop and board view. A back view with front layers failed. A nonexistent focus left the edit applied with `look_failed`. Invalid look syntax applied nothing. |
| Verification and recovery | Common DRC and ERC metadata appears once. Unchanged rule details and warning locations can be retrieved by ID. Standalone boards use a separate recovery location when project history is unavailable. | Reopened the full rule list and refused a stale approval after a clearance change. Recovered a moved part across processes with no disk edit. A sibling board received no draft. |
| Setup, inspection and errors | Setup accepts constraints, an unspecified setup page lists available pages, text searches can filter by layer, and inspection exposes check results directly. Errors include call syntax. Long positive waits cap at 300 s. | Five formerly rejected script requests passed. The sixth fixed request combined side and layers. A deliberately malformed edit reported all three problems. Work deadlines stay independent. |
| Library and fabrication | Footprint lookup includes keepout bounds and restrictions. Assembly reports count CSV rows and flag missing eligible placements. | Checked stock keepout bounds. Removing R1 flagged it and excluding it as DNP cleared that finding. This does not prove placement coordinates, rotation or BOM correctness. |
| Guidance and discovery | The skill links to 11 task pages. The default full-tool page holds 32 tools. The benchmark follows cursors. | Reinstall was identical. Installed declarations passed strict TypeScript checking. Every tool name matched in order. Clients that load all pages or the entire type files still incur their full cost. |
| Shell, plugins and Python | Compact JSON for parts and plugin commands, nested query paging, bounded unfinished log lines and charged blank log entries. Class searches omit repetitive print hints. | Plugin listing fell from 3,615 to 2,859 bytes with equal parsed JSON. A 300,000-character stream retained 2,000 pending characters with the same emitted lines. Nested paging and empty-log tests failed before the fixes and passed afterward. |
| Evaluation | Report model responses, peak input, tokens excluding cache reads, text bytes and image base64 bytes separately. | Four benchmark and agent-text tests passed. Image bytes are not vision tokens. The prompt, grading and budget were unchanged. |

## Reproduce the offline checks

The baseline is the archived Windows executable in `D:/kelvin/bench-runs/access-four-1216`. The candidate is a Mac debug build from the shared v02 tree. Platform differences limit inference. Use isolated settings and installed KiCad stock libraries. Run the commands from the repository root with the executable paths and scratch directory set. The two binaries can be tested on separate machines.

```sh
audit=docs/audit/2026-12-16
python3 -B "$audit/token_replay.py" "$baseline" > "$scratch/old.json"
python3 -B "$audit/token_replay.py" "$candidate" --check > "$scratch/new.json"
python3 -B "$audit/token_compare.py" "$scratch/old.json" "$scratch/new.json" --estimate
python3 -B "$audit/token_proof.py" "$candidate" "$scratch/proof" --check
```

[Replay](token_replay.py), [comparison](token_compare.py) and [workflow checks](token_proof.py) use real processes. The optional estimate uses tiktoken cl100k_base on the reply text after normalizing temporary project paths and UUIDs. It cannot estimate Sonnet cache reads. Both builds applied the same outline, rule and three text edits. The label subset is included in the five edits.

| Sample | Old bytes | New bytes | Old proxy tokens | New proxy tokens |
| --- | ---: | ---: | ---: | ---: |
| Five edit replies | 6,190 | 4,935 | 1,952 | 1,660 |
| Three repeated label edits | 4,049 | 3,035 | 1,296 | 1,059 |
| Bad argument reply | 1,101 | 1,138 | 285 | 307 |

The larger error includes an example and argument units. Default startup rose from 4,477 to 4,555 bytes within the 4,700-byte budget. The old aggregate guide was 27,239 bytes. The new design page is 3,302 bytes, and the aggregate remains available. The first full-tool page fell from 782,076 to 51,298 serialized bytes. Fetching all 686 tools took 782,831 bytes with cursors.

The focused run passed 83 AX, 35 CLI, 67 plugin, 13 engine and 4 benchmark tests. The agent-text, comments, file-size and whitespace checks passed. Blaze failed on an Apple Silicon JPEG intrinsic. The approved Mac Cargo fallback built the CLI and xtask. No paid rerun, full workspace test, Windows candidate run, release build or merge was performed.

## Remaining work in order

1. Replay complete designs on a single platform and measure corrections, check time and context per accepted edit. Test existing labels, values and free text, and boards where none of the offered layouts passes. Preserve locked items, prior edits and save approval.
2. Test attached sessions and clients that fetch all tool pages. Measure actual guide reads before moving type files or shrinking default images. Test the effect of image resolution on visual review accuracy.
3. Measure the remaining separate save and export turns. Keep explicit approval for arbitrary scripts that can edit unrelated rules. Verify disk digests before combining additional job types with save. A general scoring callback needs a read-only scoring phase and rollback proof first.
4. Profile distinct Python geometry calls and IPC round trips. Repeated shape lookups already cache results. Measure batching against real kipy and KiCad, and test compatibility before changing the wire protocol.
5. After approval, run fresh paired tasks with frozen binaries, identical budgets and independent grading. Include design, routing, libraries, setup, fabrication, simulation and review. Report quality, total tokens, cache reads, model responses, errors, seconds and billed cost per pair. A cheaper failed task cannot count as a win.
