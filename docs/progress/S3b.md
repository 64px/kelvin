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

## Remaining

- Before-fix test runs on seat-eng, steps 1 to 7, after-fix runs, done/S3b.md.
