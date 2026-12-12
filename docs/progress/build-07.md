# 07 · Count nets once per query

Candidate after ba192aa97. Keep isolated until the batch comparison passes. B03 sent the experiment to root before editing. The source audit recorded 16 exact lookups versus one table at 47.76/23.77 ms on StickHub and 140.15/48.67 ms on Video. Those figures describe the old build.

Net matching still uses the original natural sort and geometric filters. Unfiltered names skip pad, track and zone geometry. Only a nonempty page requests counts. One set of requested columns serves the page, with project classes prepared once. Inspection uses the same calculation and counts pads through its existing detail list. The recipe uses one complete local table, returns all maximum ties in order and names summary for details. Independent host calls still recompute. There is no shared cache, new tool or startup text.

Node executed the TSV recipe against four synthetic inputs. Empty, two tied leaders, all zero and incomplete passed. A separate Node host checked ordered pages of 94, 63 and zero synthetic parts. Rustfmt parsed the edited Rust files and git diff --check passed. No Mac build or runtime performance claim.

## PC proof pending

Use disposable copies and the seat environment. Keep the baseline and candidate binaries separate.

```sh
blaze test -p kelvin-engine --lib ax::tests
blaze test -p kelvin-engine --lib recipes_name_no_benchmark_task
blaze test -p kelvin-plugins find
"$XTASK_BIN" agent-text --kelvin "$KELVIN_BIN"
python3 docs/audit/2026-12-12/replay.py --kelvin "$KELVIN_BIN" --xtask "$XTASK_BIN" --stickhub "$KELVIN_REF/kicad/demos/stickhub"
```

Require nonzero test counts. For red, change the via increment in NetStats::new to add two and run projected_net_counts_agree_with_inspection_and_the_recorded_via_leaders. Restore, then replace the class lookup with Default and run net_class_projection_follows_undo_redo_and_rejected_project_rules. Restore and rerun both. The latter changes GND rules, undoes, redoes and aborts a different draft assignment.

For each build and demo use one script per request. Select names once in returned order from kelvin.find({kind:"net",fields:["net","pads"]}), keeping the first 16 with pads > 1 and no * or ?. For one and 16 names compare these bodies with the same names array and fields ["net","pads","vias","tracks"].

```js
return names.map(net=>kelvin.find({kind:"net",net,fields})[0])
```

```js
const a=kelvin.find({kind:"net",fields})
if(a.length!==a.matches) throw Error("incomplete")
const byName=new Map(a.map(r=>[r.net,r]))
return names.map(n=>byName.get(n))
```

Compare ordered JSON across strategies and builds. Run the last TSV recipe against a blank board, a two-net board without vias, StickHub and Video. Compare with an independent maximum over every row of the net,vias table. Expect [], both zero-count names in table order, GND 49 of 47 nets and GND 104 of 588 nets respectively. Reject truncated replies. Capture cold starts and 30 alternating warm pairs per case, raw times, p50, p95, worst, peak RSS and compact JSON request and reply bytes separately. Report other replay failures separately.
