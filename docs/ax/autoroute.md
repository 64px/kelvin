# Route a board from an agent

Use `do` with the open project. A job ID such as `j1` identifies a running call. A 12-digit hexadecimal `run_id` identifies a routing result. Only a held result accepts Keep or Discard.

| Action | Call |
| --- | --- |
| Inspect | `kelvin.query('board.autoroute_intent', {limit:50})` |
| Start | `kelvin.apply('board.autoroute', {dry_run:true})` |
| Check progress | `do {job:"j1",wait:1}` |
| Stop | `do {job:"j1",stop:true}` |
| Keep | `kelvin.apply('board.autoroute_accept', {run_id:id,mode:'all'})` |

## Example with pic_programmer

1. Open a scratch copy of the project with open. Read intent with the query above. Copy its `intent_rev` and inspect the blocking nets.
2. In do, run `kelvin.apply('board.autoroute', {plan_only:true,preset:'fast'})` to check the scope. A zero-argument run routes the board and commits directly.
3. Start a preview with `kelvin.apply('board.autoroute', {intent_rev:rev,preset:'fast',dry_run:true})` and a one-second wait. A changed override requires a new revision. Read intent again with the same overrides.
4. If do returns a job ID, poll it. The design stays busy until the job ends. Stop keeps checked work. Add `discard:true` to abandon it. A repair checkpoint marked unfilled is a preview awaiting verification.
5. Read `kelvin.query('board.autoroute_failed', {run_id:id,limit:50})` and follow `next_cursor` until null. Start at `failed_cursor` instead if you already read the first rows in the digest. The last four reports expire on a board edit.
6. Keep the preview or use `mode:'discard'`. For a subset pass `mode:'keep_and_reroute',keep_nets:['GND']` and inspect the next call before running it. A shove or repair requires a whole result. One undo restores the board.

On the Windows debug build, the Pic scratch project returned 2,285 bytes of intent, 296 bytes of running status, 8,172 bytes at completion and 1,384 bytes on Keep. The example targets were 1,270 bytes for intent and 1,749 for completion. We measured cancellation separately on One-Air-Max. Its reply used 3,748 bytes against the 697-byte example. Stop took 284 ms, above the 200 ms target.

## Routing options

Scope defaults to the board. A net list, item list or region implies its matching scope. A region includes a connection when either endpoint is inside. Keep takes priority over unlock. Repair takes moved footprint references alone or with keep masks.

| Preset | Final check | Variants | DFM | Search limit |
| --- | --- | --- | --- | --- |
| fast | fast | off | off | 30 s |
| balanced | full | on | on | 120 s |
| thorough | full | on | on | 600 s |

Explicit values win. Omitting the preset preserves the existing unlimited search with balanced settings. The router's max_seconds bounds search. The do limit bounds the job. Wait controls when do returns a job ID.

Intent pages allow 8192 bytes or 32768 with full. Failure pages allow 16384 bytes and 1 to 200 rows. Each diagnostic fits 420 bytes. A null DRC count means no count was measured.

Failure kinds include `blocked_channel`, `via_too_large`, `plane_split`, `no_plane_site`, `zone_keeps_pad_out`, `length_unsatisfiable`, `time_budget`, `no_pad_layer`, `rule_forbids` and `unknown`. Channel widths are in micrometres. The gap measures the opening centred on the sampled route.

## Command reference

| Argument | Default | Meaning |
| --- | --- | --- |
| `scope` | `"board"` | Route the board or restrict connections to items, nets or a region. |
| `region_mm` | `none` | Include connections with either end in [x1,y1,x2,y2] in millimetres. |
| `preset` | `"balanced"` | Choose routing effort. Explicit options override the preset. |
| `moved` | `none` | Repair local copper around these moved footprint references. Use alone or with keep masks. |
| `nets` | `none` | Net names: only connections of these nets are routed. |
| `items` | `none` | Pads, footprints, tracks and vias: only connections that touch them are routed. |
| `vias` | `true` | Try through vias: to change layers, and to pass under or over an obstacle. |
| `pairs` | `false` | Route the two nets of a differential pair (names ending in +/-, P/N or _P/_N) as a pair: coupled where it fits, each net alone with its own via at pad escapes, splits and necks, then the shorter net gets a meander until the lengths match. The output lists each pair with its coupled share, lengths, skew and vias. |
| `skew` | `none` | With pairs: the largest difference between the track lengths of a pair's two nets, in nanometres. Without it, the board's skew rule, else 150000. |
| `explain` | `false` | For each connection that failed, add the step that gave up, the work spent, and whether the pad can be left on any layer and a via placed near either end. |
| `keep_nets` | `none` | Protect the existing tracks and vias of these nets. Keep wins over unlock. |
| `keep_regions_mm` | `none` | Protect whole items whose bounding boxes meet any [x1,y1,x2,y2] box in this list, in mm. Keep wins over unlock. |
| `unlock_nets` | `none` | Allow shove on these nets except kept or file-locked items. |
| `unlock_regions_mm` | `none` | Allow shove on items meeting any [x1,y1,x2,y2] box in this list, in mm, except kept or file-locked items. |
| `dry_run` | `false` | Run this command alone to hold the result without editing. Use its run_id with board.autoroute_accept. |
| `shove` | `false` | Retry the connections that still fail in shove mode. Shove mode may move, merge or replace tracks and vias that were on the board before the call, of any net. |
| `field` | `true` | Search each connection over the clearance field of the board (all layers, vias anywhere) and lay the found path with the router. |
| `dfm` | `true` | Check proposed manufacturing improvements on newly routed copper. |
| `plane_cost` | `true` | Avoid crossing gaps in the adjacent reference plane. |
| `via_cost` | `30000000` | The track length in nanometres that one via is worth to the field search: a longer way on one layer is taken up to this much before a via is placed. |
| `variants` | `true` | After the field search, try the fixed layer and via variants. |
| `timing` | `false` | Add the measured times of the stages and of the connections to the output. They differ from run to run; the rest of the output does not. |
| `max_seconds` | `0` | Stop searching after this many seconds, then check and keep what is routed. 0 means no limit. A stopped run is not repeatable: the result then depends on the machine. |
| `check` | `"full"` | full: after the search, run the whole design rule check on the refilled result and list the new violations of codes the search does not guarantee in warnings. fast: skip that run. |
| `intent` | `true` | Use inferred routing priorities and constraints. |
| `confirm_hv` | `none` | Confirm possible high-voltage nets for this run. |
| `intent_rev` | `none` | Require the revision returned by board.autoroute_intent. |
| `intent_overrides` | `none` | Per-net overrides for role, skip, protect, soft, width_mm, min_width_mm and max_skew_mm. |
| `plan_only` | `false` | Read the board and the rules and report what a run would route and how, without searching or changing anything. |
