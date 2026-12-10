# S3b IPC API server robustness

Package: docs/plans/2026-12-09-release/S3b-api-server-robustness.md
Branch: t3/S3b. Seat: seat-eng (EXECUTION section 4 case 1).

## Anchors

All named functions found by name (line drift only): NNG_MAX_RECV_SIZE,
serve_pipe, read_message, negotiate, RequestClient::dial (nng.rs); Commits,
begin, end, push, the expect at editor.rs push (editor.rs); handle_with and
for_session (server.rs); board and validate_document_internal (pcb/mod.rs);
server_for and take_api (api_host.rs); why_busy (workspace/mod.rs). Engine
field is Tab pub; ApiHost is Window state, console is Tab state.

## Step 2 size findings (read on the Windows PC, 2026-12-09)

- KiCad server: libs/kinng/src/kinng.cpp, KINNG_REQUEST_SERVER::listenThread
  opens nng_rep0 and sets only NNG_OPT_RECVTIMEO to 500 ms. No
  NNG_OPT_RECVMAXSZ anywhere in libs/kinng. On nng_recv error other than
  timeout the loop breaks and the listener thread ends.
- nng 1.x default for NNG_OPT_RECVMAXSZ is unlimited (0); the 1 GiB default
  arrived later (nng PR 2281, "was unlimited"). So KiCad sets no effective
  receive limit; the bound is memory only.
- kipy client.py is not present in the KiCad 10.0.8 tree on the PC
  (no qa/tools/kipy); its recv_max_size could not be read.
- Kelvin decision: finite sanity cap MAX_MESSAGE_SIZE = 256 MiB on both
  directions (RequestServer and RequestClient.recv_max_size), oversize
  answered with AS_BAD_REQUEST then close. That is below KiCad's unlimited,
  so it is not a cap above KiCad's; the finite cap and the error response
  (KiCad ends its listener thread) still get a deviation entry for the
  orchestrator, next to the per-connection commit entry.

## For the orchestrator

- Deviation entries (step 1 commit, same commit as code): per-connection
  commits; finite 256 MiB cap with an error response instead of KiCad's
  listener-thread end. Both pending your ruling; code ships the commit
  change and the 256 MiB cap per the package.

## Done

- Anchors verified; size findings recorded above.
- Steps 1 to 7 implemented on t3/S3b (commits bef084580..e9c1a02cd).
- Before-fix runs on seat-eng: kelvin-api "test result: FAILED. 0 passed; 7
  failed; 0 ignored; 0 measured; 20 filtered out; finished in 2.00s";
  kelvin-app "test result: FAILED. 0 passed; 4 failed; 0 ignored; 0 measured;
  988 filtered out; finished in 1.24s". Every new test failed for its named
  reason (commit refused after disconnect, silent EOF on oversize, panic at
  pcb/mod.rs board(), slow client waited 1.8999503s, token rotated, session
  edited the front project, tab left with console open).
- After-fix runs on seat-eng: kelvin-api "test result: ok. 10 passed; 0
  failed; 0 ignored; 0 measured; 18 filtered out; finished in 2.01s";
  kelvin-app "test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 986
  filtered out; finished in 2.25s" (after two test fixes, below).
- Break check: head deadline forced to 3600 s in read_message;
  a_half_sent_head_ends_the_connection FAILED (left 0, right 1), restored.
- The Windows PeekNamedPipe path ran: every seat-eng run above is Windows.

## Remaining

- done/S3b.md record. Nothing else; lead review and batch build next.

## Deviations from the package text (same behaviour, recorded here)

- handle_with swaps back manually around catch_unwind instead of a Drop
  guard struct: a guard holding &mut engine cannot coexist with the
  &mut self handle call. The panic still cannot skip the swap-back.
- Step 6 drops a project's ApiServer by pruning in take_api (live keys =
  front tab plus parked tabs) instead of a hook where the engine swaps.
  Observable behaviour is the same; the drop happens at the next request.
- The oversize reply first reads the backtrace header words (at most 32
  bytes, never the body) so a real req client gets the answer under its
  own request id instead of looping to EOF.
- AppRequest::MoveItems gained connection: u64 (one line in
  crates/engine/src/core/mod.rs) so the UI move stages into the right
  connection's commit.
- The existing staged-move app test now uses one persistent connection
  (a real client keeps one per KiCad() object; dial-per-request is now
  three sessions). The session-front test switches tabs with
  workspace::park_and_add instead of replacing the engine in place.
