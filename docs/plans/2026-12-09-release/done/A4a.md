# A4a A client's cancel reaches the running command; progress; tool annotations
Lane: lead thread:delegated-task:7e8be061-a575-4f16-ac1d-224b0770659c Model: Ember 1.1 Branch: t3/a4a Commits: 7490816d4..78efe1637 (plus this record)
Files changed: 15 pre-record (+475 -65), 16 with this record; largest: cli/mcp.rs 307, cli/session.rs 62, cli/surface.rs 46, docs/ax/mcp.md 41, engine/route_report_tests.rs 14
Steps done: 1, 2, 3, 4, 5 Steps not done: proof 6 as written (real client) and proof 7 A1b smoke, both replaced/not run per lead notes 1; real client: not run
Anchors that had moved or were gone: none gone; `engine.rs` is core/mod.rs (Engine + `around`, plus literals in engine_open.rs); the router job creation sits in `autoroute()` (pcb_route_auto.rs:549), not :486
Ran: seat-mac build -p xtask -p kelvin-cli: "Finished dev profile", exit 0 (2 Engine literals in engine_open.rs needed the new field)
Ran: seat-mac test -p kelvin-cli (4 proof tests + 7 neighbours incl. byte caps): "test result: ok. 11 passed; 0 failed"
Ran: seat-mac test -p kelvin-engine an_agent_run_of_the_router_stops_when_the_engine_job_is_discarded: "1 passed; 0 failed" (final tree, 0.80 s)
Ran: scripted client (/tmp/a4a_proof.py, built kelvin mcp --full-tools on a generated 80-net board under $TMPDIR): no reply for cancelled id=2, ping answered, save wrote [], "PROOF OK: design unchanged after cancelled board.autoroute", sha256 acd8e312... unchanged
Ran: xtask file-size/test-bar/dead-pub/comments/swallow/dup-fn/empty-hint: "0 problems" / "0 forbidden" each (file-size first failed mod.rs 1006 lines; accessors moved to engine_open.rs, now 999)
Ran: xtask agent-text --kelvin <seat kelvin> --update then check: "agent-text: ok, hash a2a58f320c9a3324a7bb5399c8896094b251911cf60b1ecfd67e4275d93fe87a (tools/list 4470 B, instructions 3851 B), no denied names"; ceiling 4514 B kept; kicad-cli-check not run (known fail on xtask env.rs, not this diff)
Tests added: a_cancel_for_a_running_call_discards_its_job_and_sends_no_reply (guards MCP contract; seen failing: discard->cancel gave "left: Finish right: Discard")
Tests added: a_cancelled_call_that_changed_the_design_is_named_in_the_next_reply (pins silent change; seen failing: revision != flipped to ==, next do text was plain "done")
Tests added: progress_notifications_increase_and_stop_with_the_reply (guards contract; seen failing: progress_note forced None, zero notifications)
Tests added: tools_list_marks_only_search_read_only (guards no writing tool read-only, legacy none; seen failing: search readOnlyHint removed)
Tests added: an_agent_run_of_the_router_stops_when_the_engine_job_is_discarded (guards contract; seen failing: fresh Job::default(), stopped null vs discarded, 40 routed)
Scenes rendered and judged: none (no screen changes)
Bytes: tools/list 4464 B before, 4470 B after (titles+annotations +372 B); shortened 349 B of source text to stay under the 4514 B ceiling
Shortened sentences (cli surface.rs): OPEN ("and returns"->"; returns", "Needed only for this digest: `do` opens a given path itself"->"`do` opens a path itself; this is only for the digest", "adds the violations"->"adds violations", part list slashes); DO_PATH ("instead of a separate open" dropped); DO_TAIL code/plan/after-change DRC+ERC/save-gate/plugin/files/3D sentences tightened, same facts; schemas: discard, code (`return` the answer), verify, path, create, focus, plugin action list, accept reasons
Shortened sentences (ax surface.rs): render description and size description; search description and detail description
Deviations from the package: annotations carry only hints differing from MCP defaults and no annotations.title (lead note 2); legacy titles dropped after measuring 5939 B + 1050 B instructions over the 6900 B cap (default render/search titles set in surface.rs, plugin tools keep titles); attached `open` is readOnly (it has no discard); Job::set_limit added with Mutex deadline; progress loop polls after input EOF instead of breaking to join
Unsure about: late note prefixes only do/open replies (legacy execute/edit replies get none); progress elapsed counts from begin_call, not worker start; instructions measured 3851 B vs pinned 3850 B with do_tool text untouched by this diff
Lead's verdict:
