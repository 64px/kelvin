# Three routing problems a designer should never have to work around

[Release plan](../../plans/2026-12-12-kelvin-release-plan.md) · [Audit](README.md) · [18 measured cases](routing.txt) · [Replay](routing.py) · [Five example boards](layout/)

**Make the result match the gesture, keep the whole selection intact, and explain what makes a route worth keeping.** I read all three posts, inspected the two board images, watched samples of both before/after pairs and read both patches. Both changes merged in Robbe Derks's fork. Kelvin ports KiCad 10.0.8. Its current manual drag behavior and quality review still need work.

The evidence below comes from the Mac binary identified in the [audit](README.md#release-evidence-and-repeatability). I drove the engine through `kelvin mcp --full-tools` and inspected the saved boards. The editor evidence for drag eligibility is from source. The videos show the author's build. I did not interactively drag in a Kelvin window or rerun the authors' boards.

## 1. A trace should stop at the obstacle and stay where the designer sees it

[Robbe Derks, day 1](https://x.com/robbederks/status/2131018891853701265) · [Walkaround patch and tests](https://github.com/robbederks/kicad-source/pull/1)

In the original clip around 6.8–11.9 s, the designer keeps trying to position a trace in a dense fanout. The patch searches between a reachable position and a blocked pointer. That removes the need to approach a clearance boundary slowly to land a good last sample.

**Kelvin reproduction.** In [end](layout/end.kicad_pcb), a 0.25 mm trace ends at (15, 20). Another net blocks (18, 20). Drag the endpoint along Y = 20 in Walkaround mode. Vary just one intermediate cursor event. Release at X = 18 every time.

| Intermediate X, mm | 15.1 | 16 | 17 | 17.4 | 17.5 | 17.6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Saved endpoint X, mm | 15.1 | 16 | 17 | 17.4 | 17.5 | 15 |

The same destination produced six results. A legal point at 17.5 is demonstrated by the fifth run. The sixth ended 2.5 mm short of that point. In the first run `route_move` and `route_drag_fix` reported `end` at 18, while the saved segment ended at 15.1. A client needs to distinguish the cursor from applied geometry. [Drag failure](../../../crates/engine/src/router/pns_dragger.rs#L742) restores an older solution. [Drop](../../../crates/engine/src/router/pns_dragger.rs#L715) can retry at the last valid point.

**Add to 0.2.0.** U4c2 is working on routing controls and tune preview. The inspected change at `3d5dbc73f` does not fix the manual drag solver. Give the engine owner this separate case and have U4c2 verify what appears under the cursor.

- Keep the actual cursor free. Draw the last feasible copper at the boundary. When blocked, a small witness line can show the remaining distance. Reveal the obstructing net and applicable rule on pause or inspection. No modal, repeated toast or pointer warp.
- Probe back along the user's motion within the current route topology. Bound the work, retain the best **valid** candidate and publish its geometry and revision together. Obstacles need not make the entire ray monotonic. Never jump through an obstacle to find a different corridor.
- Drop the displayed candidate or decline a stale one. Give the agent requested and applied coordinates, blocker and status. If no change is possible, keep the original and explain why. Preserve explicit force behavior separately.
- **Pass** when slow moves, a jump, reversal and coalesced events reach the same feasible boundary within the declared solver tolerance on this fixture. The committed vertices must match the last valid preview exactly. Check escape, undo, snap, grid off, arcs, a moving obstacle and another net. Measure worst-frame time on a dense fanout.

## 2. A group of vias should move as one selection

[Robbe Derks, day 2](https://x.com/robbederks/status/2131315316391338399) · [Multi-via patch and tests](https://github.com/robbederks/kicad-source/pull/2)

At about 6.1–8.6 s in the second clip, two vias move away from adjacent pads together, keeping their spacing while both tracks extend. A reply asks for routing several traces together. That is a distinct future action. The demonstrated fix is dragging an existing group.

**Kelvin reproduction.** [Vias](layout/vias.kicad_pcb) contains three through vias at X = 20 mm on different nets with tracks on both sides. Grab the middle one. Drag +2 mm horizontally. The following saved positions repeated in Walkaround, Shove and Mark Obstacles.

| Selection order | Top X | Middle X | Bottom X |
| --- | ---: | ---: | ---: |
| Middle alone, control | 20 | 22 | 20 |
| Middle, bottom | 20 | 22 | 20 |
| Bottom, middle | 20 | 20 | 20 |
| Expected for either pair | 20 | 22 | 22 |

There are **two boundaries**. [The app](../../../crates/app/src/shell/tools/route.rs#L265) permits multiple straight tracks but filters out multiple vias on the router path. [The tool](../../../crates/engine/src/router/router_tool.rs#L366) accepts the set. [Router dispatch](../../../crates/engine/src/router/pns_router/mod.rs#L250) selects a multi-dragger only for multiple segments or arcs. [The single dragger](../../../crates/engine/src/router/pns_dragger.rs#L285) starts from the first primitive. Simply enabling the UI would expose an incomplete move.

**Add to 0.2.0.** Coordinate the engine change with U4c2 and U4c3. Autorouter via arrays in R1-S5b address a different task.

- Until group drag is supported, decline unsupported sets before mutation and identify the blocking item. Keep the selection. Never silently reduce it to one item.
- Let the via under the pointer lead regardless of selection order. Collect the fanout on every connected layer before moving anything. Translate the group by one delta and rebuild a shared segment once. Keep net, layer span, via type, sizes, drill and relative offsets. Treat locked objects explicitly.
- Preview and validate the entire group. If one member blocks, show which one and either hold the whole group at a feasible delta or refuse it. One drop, one change, one undo. Escape restores all geometry. Expose the moved set, effective delta and blocked IDs to an agent without requiring a per-via loop.
- **Pass** the table in all three modes and both orders. Add a same-net pair joined by a segment, mixed nets, inner layers, an unselected neighbor, a locked member, blocked fanout, cancel, undo, redo and save/reopen. Compare connectivity and exact pad endpoints. Timing must remain interactive for a row of vias.

Keep the [port policy](../../deviations.md) visible for both interactions. Specify these as explicit Kelvin editing behaviors with the existing KiCad-compatible commands preserved. Review and record any core divergence through the project's normal process. The fork is evidence of intent, not a new upstream baseline.

## 3. A clean rules report cannot grade the layout

[Daniel Rupawalla's comparison](https://x.com/danielrupawalla/status/2131445104737132825) puts a compact layout beside one with peripheral routes and remote capacitor banks. The author reports more vias and poor pin connections despite passing checks. The images alone cannot establish hidden-layer connectivity, electrical performance or a model ranking.

**Kelvin reproduction.** I built two versions of a simple board with identical parts and pad locations, plus a placement control. Only the U1.1-to-C1.1 supply branch changes in the pair. The direct branch is 4 mm. The detour goes 2 + 8 + 4 + 8 + 2 mm and uses two vias. The ground branch stays at 4 mm. Lengths are planar centerlines and exclude the via barrels.

| Project | Pad separation | Supply path | Vias on path | Kelvin decoupling findings |
| --- | ---: | ---: | ---: | ---: |
| [Direct](layout/direct.kicad_pcb) · [copper](frames/direct-copper.png) | 4 mm | 4 mm | 0 | 0 |
| [Detour](layout/detour.kicad_pcb) · [copper](frames/detour-copper.png) | 4 mm | 24 mm | 2 | 0 |
| [Far](layout/far.kicad_pcb) · [copper](frames/far-copper.png) | 14 mm | 14 mm | 0 | 1 |

All three had zero Kelvin DRC errors and the same three missing-library warnings. Review checked one power pin on each. The first two returned no warnings or advisories. The third identified C1 at 14 mm. These are board-only fixtures. There is no schematic ERC or physical validation here.

[Current review](../../../crates/engine/src/ax/review/power.rs#L116) uses a [6.35 mm straight-line heuristic](../../../crates/engine/src/ax/review/mod.rs#L38). It catches the far case. [Agent route grading](../../../xtask/src/bench_agent/grade.rs#L273) records length and via counts without turning them into quality verdicts in that function. The separate [router scorer](../../../xtask/src/router_bench/score.rs#L382) already measures detours. Use it.

**Finish what is underway.** R1-S2b scoring is merged. [S4a](../../plans/2026-12-09-release/R1-S4a-intent-core.md) is working on intent. [S5a](../../plans/2026-12-09-release/R1-S5a-plane-map-and-pad-to-plane.md), [S5b](../../plans/2026-12-09-release/R1-S5b-power-and-decoupling.md) and [S9a](../../plans/2026-12-09-release/R1-S9a-direction-and-geometry.md) cover planes, power routing, a loop proxy and redundant vias. **The missing connection** is carrying these measurements through manual edits, review, agent grading and the decision to accept.

1. Keep legality, measured quality and unknowns separate. For each intended supply pin, identify the intended capacitor pair, trace the actual copper path and relevant return, and distinguish disconnected, indirect, plane-connected and unassessed. Prefer explicit intent. Show ambiguity when multiple parts share a rail. Missing information must never earn a clean quality grade.
2. At placement, show relevant pins and distances. During routing, measure path length, avoidable transitions, return discontinuities and edge detours. Explain the particular constraint. A via to an appropriate plane, intentional tuning length, a keepout or a necessary escape is not waste by default. Do not assign an inductance or claim signal integrity from geometry alone.
3. In review, highlight the suspect path with one action. Show “U1.1 to C1.1 · 24 mm of copper · 2 vias · pads 4 mm apart”. Offer a local repair preview that preserves locked and unrelated copper. Report before/after metrics, new violations and omissions in the same result for the person and agent. Never silently reroute a finished board.
4. Grade matched alternatives on identical constraints. Require the direct board to outrank this detour with the reason attached. Flag the far control at placement. Add isolated variants for a detour without vias, unnecessary layer changes, same-net wrong branch, missing return, necessary plane transitions and deliberate length matching. Include a blind designer preference and minutes of rework on unfamiliar boards. A design that needs a restart cannot pass on DRC alone.

## Repeat the measurements

```sh
python3 docs/audit/2026-12-12/routing.py --kelvin "$KELVIN_BIN"
```

[routing.py](routing.py) copies the five local fixtures to temporary folders, uses [the existing MCP driver](../../../tools/ax/mcp_session.py) for six endpoint trials and nine via trials, then calls `ax check` and `ax review` on the three layouts. Its exit status reports whether measurements completed. Compare [the observed values](routing.txt) to the acceptance criteria above. The PNGs use the same 600 px view, F.Cu and B.Cu, and box [14, 8, 36, 25] mm.
