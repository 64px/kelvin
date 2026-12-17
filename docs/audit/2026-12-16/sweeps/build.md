# kelvin.build finish: syntax for the guide and d.ts

Status: syntax is final. `node --check` and a Node run with a stubbed `kelvin` pass. No cargo build or Rust test has run; the root compiles and verifies.

## Call

```js
return kelvin.build({
  parts: [...], nets: {...},
  board: {place: "auto", size_mm: [30, 20], holes: 2},
  finish: true,   // or {max_seconds: 60, pour: {net: "GND", layers: ["F.Cu"]}}
});
```

`finish` is opt-in. Without it (or with `false`), build and dry_run act as before, apart from the two dry_run fixes below.

It needs `board.place: "auto"`. In order it places, routes the open connections of the spec's nets, pours (only when `pour` is given), tidies the reference labels of the footprints this call added, and counts what is still unconnected. It never saves.

- `max_seconds`: router time, 1 to 600, default 60. A large board also needs a longer `do {limit}` (scripts get 120 s by default).
- `pour`: the arguments of `kelvin.board.pour`. `net` must be a net of the spec, written as in `nets`. Layers that already hold a zone of that net are left alone.
- Routing is one `board.autoroute` run with `retry: true`. `shove` is on only when the board had no track or via before the call.
- Placement gate: if a part is not on the board, does not fit, or adds a courtyard overlap, nothing is kept (`finish.applied: false`). Set `board.anchors_mm` or `size_mm` and run the same call again.
- `dry_run: true` validates everything and runs placement, pour and label tidy on a copy. It does not route.
- A second identical call changes nothing when the first one connected everything.

## Report

`finish` is added to the usual build report:

```ts
finish?: {
  applied: boolean;
  blocked?: string[];
  route?: {routed: number; of: number; vias: number; shove: boolean; stopped?: string; next?: object | string} | {nets: number; run: false};
  pour?: {net: string; added: string[]; kept: string[]};
  fill_refused?: number;
  silk?: {moved: number; left: {reference: string; why: string}[]};
  unconnected?: {total: number; nets: string[]};
}
```

`route`, `pour` and `silk` are absent when there was nothing to do. `next` in the report names the following step.

## d.ts spec addition

```ts
finish?: boolean | {max_seconds?: number; pour?: {net: string; layers: string[]; clearance_mm?: number; min_width_mm?: number; thermal_gap_mm?: number; spoke_width_mm?: number; pad_connection?: string}}
```

## Suggested d.ts sentence

finish: true (or {max_seconds, pour}) also routes the spec's nets, pours, tidies the new reference labels and reports what is left unconnected. If placement has a problem it keeps nothing. It does not save.

## Suggested guide text

Replace the dry-run wrapper and the separate route, tidy and pour calls in "New design" with one `kelvin.build({...spec, finish: {pour: {net: "GND", layers: ["F.Cu"]}}})`. Then check `finish.unconnected.total` and save with `do {save: true}`.

## dry_run fixes (also without finish)

- A dry run that failed part way returned `null`. It now throws the engine error.
- A non-boolean `dry_run` (such as `"true"`) ran for real. It is now a spec problem.
