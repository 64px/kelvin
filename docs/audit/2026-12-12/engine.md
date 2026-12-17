# Kelvin engine checks · 12 December 2026

**Fix repeated searches first.** I checked the same three algorithms in Kelvin and KiCad 10.0.8. Two more experiments tested how agents ask for data. No engine code changed.

These are diagnostics from the [Mac debug binary](README.md#release-evidence-and-repeatability) with SHA-256 starting `2677c9bb`. I ran it offline on disposable demo copies on a busy machine. I inspected Kelvin at `349fba720` and KiCad at `e432beac`. Rerun on the release build before estimating product speed.

## 1. A connection that does not exist

StickHub connects U1 pin 3 to R7 pin 2 on /LED1. R8 pin 2 is on /LED2. The [path search](../../../crates/engine/src/pcb/connectivity/from_to_cache.rs#L87) scans all endpoint names for each candidate pad. The [cache](../../../crates/engine/src/pcb/connectivity/from_to_cache.rs#L162) remembers found paths. An empty result leaves nothing to reuse. [KiCad has both patterns](https://gitlab.com/kicad/code/kicad/-/blob/10.0.8/pcbnew/connectivity/from_to_cache.cpp#L134).

I timed the length check inside `KELVIN_DRC_TRACE=1 kelvin pcb drc --format json -o out.json StickHub.kicad_pcb`. Each row has five runs, alternating order within each pair. Timings exclude the other checks.

| Experiment | Length check in seconds | Median |
| --- | --- | ---: |
| A · Path to R7 exists | .08, .03, .05, .05, .03 | .05 s |
| A · No path to R8 | 1.20, .87, 1.35, 1.73, 1.45 | 1.35 s |
| B · No path to R8 | .86, .78, .82, 2.03, 1.21 | .86 s |
| B · Same query limited to /LED1 first | .07, .05, .07, .07, .01 | .07 s |

For B, I added `A.NetName == '/LED1' && ` before the condition below on a copy. Both versions produced the same violation, unconnected and schematic parity lists. For A, I also tried R7-2 as the destination. With a 0.001 mm limit the R7 control flagged the 1.422 mm path with and without the filter. The R8 control never flagged it. The fixture reported 94 unrelated library issues.

```text
(version 1)
(rule "test_one_connection"
 (condition "A.fromTo('U1-3','R8-2')")
 (constraint length (max 1000mm)))
```

**Proposed fix.** Remember misses for the same board, connectivity and rule scope. Index both names of each pad. Clear stale results on rebuild, including a rebuild during a query. Retain wildcard and multiple-path behavior. The filter demonstrates avoidable work on this board. It does not measure the proposed cache or justify rewriting anyone’s rules.

## 2. Repeating a channel

[Kelvin](../../../crates/engine/src/pcb/connectivity/topo_match.rs#L380) and [KiCad](https://gitlab.com/kicad/code/kicad/-/blob/10.0.8/pcbnew/connectivity/topo_match.cpp#L690) initially compare every part in one channel with every part in another. On the mixer demo, `board.multichannel_areas` matched CH4 to all three other channels. Each pair had 26 × 26 possible matches. Just 192 of 676 pairs shared the footprint and pad count required by [the existing test](../../../crates/engine/src/pcb/connectivity/topo_match.rs#L305). I counted those pairs from the engine’s part list.

**Proposed fix.** Group candidates by those two properties first. Preserve the original match order, connectivity test and reasons when nothing matches. These are candidate counts. Time the complete command before adopting the change.

## 3. Drawing connection guides between copper areas

[Kelvin](../../../crates/engine/src/pcb/connectivity/ratsnest.rs#L250) and [KiCad](https://gitlab.com/kicad/code/kicad/-/blob/10.0.8/pcbnew/ratsnest/ratsnest_data.cpp#L450) sort every eligible pair of area centers and inspect the first three. Profile boards with many islands. Try keeping only three candidates, falling back to the original order on ties. Verify the same guide endpoints. This is an unmeasured idea.

## 4. Answering an agent

Both timing strategies used one local agent request. They returned identical names and pad, via and track counts for the first 16 nets with multiple pads and no wildcard characters. After warmup I alternated nine pairs per project. The first strategy ran 16 exact lookups inside one script. The second built one lookup table inside the script. Only the requested rows went back to the caller.

| Project | 16 lookups, median | One table, median |
| --- | ---: | ---: |
| StickHub | 47.76 ms | 23.77 ms |
| Video | 140.15 ms | 48.67 ms |

[Net search](../../../crates/engine/src/ax/find.rs#L658) counts pads, tracks, vias and open connections before filtering. [Inspection](../../../crates/engine/src/ax/summary.rs#L375) also requests those counts. Reuse them within one design revision, isolating drafts from committed edits. Skip unused fields. Measure one lookup as well as many, including the memory cost.

For “Which net has the most vias?” I counted the compact JSON arguments and reply text with `o200k_base`. StickHub returned 47 of 47 nets. The full table took 26 + 434 tokens. The local calculation took 62 + 13 and returned GND with 49 vias. Sorting independently confirmed the runner-up was +5V with 9. The two requests return different amounts of detail. These figures exclude reasoning, tool definitions and protocol overhead.

```js
const nets=kelvin.find({kind:"net",limit:10000,fields:["net","vias"]});
const max=Math.max(...nets.map(n=>n.vias));
return nets.filter(n=>n.vias===max).map(n=>[n.net,n.vias]);
```

On Video the script saw all 588 nets, while the full reply needed pages. For a general feature, check completeness inside Kelvin, handle empty results and ties, and let the user or agent request evidence on demand.
