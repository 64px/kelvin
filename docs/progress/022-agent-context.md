# 0.2.2 lane agent-context

Plan: `docs/plans/2026-12-20-0.2.2.md` section 5 (kept outside the branch); ranks 5 and 6 of `docs/plans/2026-12-18-attach-agent-efficiency.md`. Branch `022-agent-context`, PC seat `seat-router`. Evidence folder: `~/kelvin-build/022/agent-context/`.

## What the lane does

1. `render {look: "grid"}` (`crates/engine/src/ax/grid.rs`): a character map of the board, at most 288 cells, one character per square cell (`#` part, `k` keepout that forbids tracks or footprints, `1` to `9` unrouted connections crossing the cell, `.` free), then the free rectangles and keepout boxes in mm. Same `box` and `focus` arguments as `look: "text"`.
2. Shorter edit replies: the unsaved files are named once until they change or a save clears them; a text `check` reply carries no `took_ms` (JSON keeps it for the harness scripts). The rule id stays random per session: an existing test pins that a rule id never carries over to a new session, and making it deterministic gained too little.
3. A warm Claude in the Agent Bar (`agentbar/{agents,run,mod}.rs`): Claude starts with `--input-format stream-json`, an answered run is kept as `Bar.warm` for the next message (same process, same attach connection, same prompt cache) and ends itself 5 minutes after its last answer by closing its input. Codex and Droid cannot keep an input open and start per message as before.
4. `.kelvin/intent.toml` (`crates/plugins/src/intent.rs`): `fab`, `rails`, `critical_nets`, `high_speed_nets`, `locked_parts`, `notes`. `open` and `summary` show it (`intent`, or `intent_problem`); `kelvin.intent()` reads it, `kelvin.intent({...})` replaces the keys it names. It never touches a KiCad file.
