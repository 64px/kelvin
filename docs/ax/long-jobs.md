# Long runs and unsaved work

This page covers `kelvin mcp`. A server attached to the app (`--attach`) leaves both to the app.

## Arguments of `do`

| Argument | Meaning | Default |
| --- | --- | --- |
| `wait` | Seconds this call waits for its own run, 1 to 300. | 45 |
| `limit` | Seconds the run may take, 1 to 900. | 120 |
| `job` | A job id. The call reports that job and runs nothing. | |
| `from` | With `job: "r1"`: byte offset into a kept script result. | 0 |
| `stop` | With `job`: stop it and keep what is checked. | |
| `discard` | With `job` and `stop`: drop what the router laid. | |
| `recover` | Write the unsaved work of an earlier session over the files. | |

## Jobs

A run that is not done after `wait` seconds answers early:

```
job: j3
state: running
phase: Routing 20 of 150
elapsed: 46 s
design: busy until it ends; nothing else can be read or changed meanwhile
next: do {job: "j3", wait: 120} waits; do {job: "j3", stop: true} stops it and keeps what is checked
```

The server holds one design on one thread, so until the job ends every other tool call answers `the design is busy with job j3`. `ping`, `tools/list` and notifications are answered as usual.

## Kept script results

A script result cut at 6,000 bytes is kept whole when it is at most 24,000 bytes, as `r1`, `r2` and so on; the last 8 are kept. The reply that cut it says `result_id` and the call that reads it:

```
result_id: r1
hint: do {job: "r1", from: 0} reads the full result in pages of at most 6000 bytes
```

`do {job: "r1", from: n}` answers with at most 6,000 bytes of the result from byte `n`, with `result_bytes` and `next_from` while more remains. The pages joined are the full result. A result over 24,000 bytes is not kept; its reply says to slice it in the script. Opening another design drops the kept results.

`do {job: "j3"}` returns `state: done`, `stopped` or `cancelled` and then the reply of the call. The server keeps the last 8 runs that took more than 3 s, did not end well or went on in the background, 16 KB of each. A quick call has no `job` line.

A `notifications/cancelled` for a call that already answered with a job does nothing. Stop it with `do {job, stop: true}`.

## Limits and stops

The autorouter is the one command that stops in the middle and keeps a part. Its reply says `stopped`, `left` (how many connections were not tried) and `continue` (the call that routes up to 20 of those nets). A script cut off by the clock keeps nothing: the failed run is rewound.

The script has 15 s past `limit` to report what the router did. A script's own work outside `kelvin.*` calls still has 5 s of CPU time, which a loop that never ends reaches first.

Zone fill and DRC have no stop points yet.

## Recovery of unsaved work

After a `do` that changed a board or a sheet, the server writes a recovery copy to the project's local history, at most once every 10 s, and writes the last one when its input closes. It follows the auto-backup settings: with auto-backup off, no copy is written.

The next `open`, or the first `do`, of that project says what is there:

```
next: "an earlier session left unsaved work; do {recover: true} writes it over these files, open with discard: true drops it"
recovery:
  autosaved: "2026-Dec-10 10:35:25 UTC"
  files[1]: board.kicad_pcb
```

Nothing is written without `recover: true`. `open` with `discard: true` drops the offer.

A killed process keeps the last copy it wrote. Changes made less than 10 s after that copy are missing from it unless a later `do` ran.

## No MCP tasks

The server does not implement `tasks/*` (SEP-1686). It is experimental, no client is shown to act on it, and it assumes a server that stays usable while a task runs. This one does not: one thread owns the design.

## Where Kelvin goes beyond the specification

1. The model gets the phase of a run: Claude Code shows progress notifications to people only, so a poll result is the way for the model to see them.
2. A reply the client never received is kept and can be asked for again.
3. `stop` and `limit` are arguments an agent can send, because an agent cannot send `notifications/cancelled`.
4. A session's unsaved work outlives its process.
