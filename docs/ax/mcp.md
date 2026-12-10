# Kelvin MCP server: cancel, progress, annotations

The `kelvin mcp` server speaks MCP 2025-06-18 over stdio. One call runs at a time; a second request during a call is refused with -32000, while `ping` is answered at once.

## Cancelling a call

A client sends `notifications/cancelled` with the `requestId` of the running call. The server discards the call's job and sends no reply for that request. Discarding is not stopping: nothing of the call is kept where the command checks its job between steps.

What stops today:

- `board.autoroute` through the agent tools. The router checks the job between connections and stages, and a discarded run keeps none of its tracks, so the design is as it was before the call. `max_seconds` still applies on top, through the same job.
- A script stops between `kelvin.*` calls only where the call it makes checks the job. JavaScript itself runs to its next `kelvin.*` call.

What does not stop: every other command runs to the end, including zone fill and DRC until their owners add the job check. If such a call had already changed the design when the cancel arrived, the change stays. The next `do` or `open` reply then starts with a line naming the cancelled call, for example `call 3 was cancelled after it had changed the design; the change is still there. do {undo: "undo"} takes it back`. The server never undoes by itself, because a person attached to the app may have edited in between.

An agent cannot cancel a call: it cannot send a notification. Cancelling for the agent is `do {job, stop: true}` from A4b, which does not exist yet.

Attached calls (the app holds the design) cancel differently: the cancel withdraws the proposal the call is waiting on, and the call returns the cancelled error to its caller inside the app. No MCP reply is sent either way.

## Progress

A call that carries `params._meta.progressToken` gets `notifications/progress` about every 2 seconds while it runs:

```json
{"jsonrpc":"2.0","method":"notifications/progress","params":{"progressToken":"tok","progress":2041,"message":"Routing 12 of 40 (2 s)"}}
```

`progress` is the elapsed milliseconds, so it always increases; `total` is omitted. The message is the job's phase label, with `done of total` when the job has counts, plus the elapsed seconds in parentheses. A call without a token gets nothing, and nothing is sent after the reply. The server declares no progress capability in `initialize`; progress is for the person and the logs, not for the model.

## Tool annotations

`tools/list` carries a `title` per tool and `annotations` where a hint differs from the MCP defaults (`readOnlyHint` false, `destructiveHint` true, `idempotentHint` false, `openWorldHint` true). Only the differing hints are written, and there is no `annotations.title`; the tool's `title` carries it.

| Tool | readOnlyHint | destructiveHint | idempotentHint | openWorldHint | Why |
| --- | --- | --- | --- | --- | --- |
| `open` | false | true | true | false | `discard: true` throws away unsaved work; the digest alone changes nothing |
| `do` | false | false | false | false | edits the design; the save gate refuses writes that lose work |
| `render` | false | false | true | false | with `save` it writes a PNG inside the project |
| `search` | true | false | true | false | reads the API reference |

The attached surface marks its `open` read-only instead: it only reads the digest of the design the app has open, and has no `discard`. The legacy ten-tool surface and `--full-tools` carry titles but no annotations. Annotations are hints that clients treat as untrusted; nothing in Kelvin relies on them.
