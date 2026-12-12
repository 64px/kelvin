# How this plan is carried out: fast, and without wasted work

Written 2026-12-09 from the owner's rulings of that evening. Read it after `README.md` and before you start anything. It is short on purpose; where it and a package disagree about how much to build, test or measure, **this file wins**. Where it and `AGENTS.md` disagree about who may start agents and on which model, this file wins **for this plan only**; `AGENTS.md` is not edited, because the owner's free Ember period is short ("the unlimited/free ember is only for a week, so i doubt editing agents.md which will be for the long term is a good idea").

## 1. The owner's words

- "i dont think ALL lanes need a build do they? like some can just get away with a small test, or verification and then a bigger build can happen with a lot of smaller things merged and then checks ... you dont need to build every single thing."
- "make sure like excessive dredge slop doesnt occur ... so many mechanical checks its just wasting time, usage. like wasting away time by running pointless builds, pointless tests, wasting away usage, by repeating work that exists."
- "its okay if ember did SLIGHTLY belowpar of sonnet, after ALL is finished, i'll come back to you and you can just go through ALL 165 things to see quality and we can do the final checking up here."
- "unlimited ember is literally unlimited ember. you can use as many lanes as you want, but ... sometimes overuse of subagents just again creates the excess dredge slop."
- "the agent benchmark, i think it should be like after all the changes we run the benchmark once, to not waste my subscription usage but like u can measure all together."
- "windows pc is soon going to have about 100 gb on C: and can run upto 4 build lanes."
- Later the same evening: "if compute is low, like my macbook pro is struggling, agents can be started on mac-tailscale and on win-pc too. ill log into ember there too, and through t3 code they can be started there too. so its like spread out. and builds can be done on this macbook pro too. ill clean up the macbook pro soon." "technically 5 seats i assume." On the end of the free Ember week: "oh we'll be done long before it ends." On the benchmark: "ofc ill approve the benchmark."

## 2. Three rules that follow

1. **Work is checked once, at the cheapest place that can catch the fault.** A lane checks what only it can know (its own logic, its own screen). A batch checks what needs a build. The end checks what needs hours or money. Nothing is checked twice on the way.
2. **A run that cannot change a decision is not run.** Before a build, a test run, a gate or an agent run, the one who starts it can say what it will do differently if it fails. "To be sure" is not an answer.
3. **Slightly below par is accepted during the build; quality is judged at the end.** A lead sends work back for a failed proof or a screen that misses the design bar, not for style. The full quality pass over all 165 packages happens once, after everything is merged, in the audit thread (section 8).

## 3. Builds: five seats, not one build per lane

A lane has a git worktree and **no build directory of its own**. Builds happen in **seats**. A seat is a fixed checkout and a fixed build directory that stays warm, four on the Windows PC and one on the MacBook Pro; work is sent to it, built, and the result comes back.

| Seat | Builds | Used by groups |
| --- | --- | --- |
| `seat-app1` | `kelvin-app` and its tests, scene snapshots | W, T-C, O-L |
| `seat-app2` | `kelvin-app` and its tests, scene snapshots | U-1, U-2, U-3 |
| `seat-eng` | `kelvin-engine`, `kelvin-ax`, `kelvin-cli`, `kelvin-plugins`, `kelvin-api`, `xtask` | S-1, S-2, the engine parts of T-C; A-1, A-2, A-3 too while `seat-mac` is closed |
| `seat-router` | engine with the router tests and `router_bench` | R-1, R-2 |
| `seat-mac` (MacBook Pro) | the same crates as `seat-eng`, through `CARGO_INCREMENTAL=1 ~/kelvin-build/lane-cargo seat-mac <cargo args>` run in the batch's worktree | A-1, A-2, A-3 |

- Four seats is the PC's limit once drive C has about 100 GB free (the owner's number; 65 GB free on 2026-12-09 18:42 with five gardening lanes building; check `df` before the first build, and keep the floor of `AGENTS.md`). Until then use as many as fit.
- **`seat-mac` opens when the MacBook Pro has 30 GB free** (13 GB free on 2026-12-09; the owner is cleaning it). `lane-cargo` refuses under its 12 GB floor by itself. The Mac mini builds nothing.
- **The seat mechanism is written and waits for the gardener.** `~/kelvin-build/pc-sh.seat` is `pc-sh` with one addition: with `PC_SEAT=<seat>` set, the checkout, lock, build directory and scratch folder on the PC are named by the seat (`C:/kelvin-build/wt/v02-<seat>`, `target-v02-<seat>`), and the files still come from the caller's worktree `~/Honey/kelvin-wt/<lane>`. Without `PC_SEAT` it behaves as `pc-sh` does (a read-only `--peek` on the PC confirmed that on 2026-12-09; no seat build has run yet). The live `pc-sh` was left alone because five gardening lanes held it. When the gardening thread is done: `mv ~/kelvin-build/pc-sh.seat ~/kelvin-build/pc-sh`, then one real check per seat: `PC_SEAT=seat-app1 pc-sh <lane> 'cargo build -p kelvin-app'`. A second call on a busy seat exits 76; the caller waits and retries.
- **A seat does not compile the same code twice.** `cargo check` and `cargo build` keep separate artifacts. A batch that will run tests or render scenes goes straight to `cargo test` or the app build and skips the check; the tests of one batch run in one `cargo test -p <crate> -- <name> <name>` call. The daily `cargo check --workspace --all-targets` always runs on `seat-eng`, so its check artifacts stay warm in one place.
- A seat run says what it runs: `cargo check -p <crate>`, or `cargo test -p <crate> <test name>`, or the app build with `--snap <scene>` for named scenes. Never the whole test suite, never `--workspace` (that is the orchestrator's daily pass). Most seat time belongs to the leads' batches; a lane uses a seat only in the four cases of section 4.

### Where the agents run

Agents may run on three machines, so that no one machine carries them all (the owner's words in section 1). An agent process is light, since the model runs elsewhere; what it needs on its machine is the repository, its worktree and a way to reach a seat.

| Machine | T3 Code | Muse Code (Ember) on 2026-12-09 | Still to do |
| --- | --- | --- | --- |
| MacBook Pro | this environment | installed, signed in | nothing |
| Mac mini | linked (`63332e06-b202-4d4e-8b9a-2bf849c2ff49`), reachable | 1.4.28 in `~/.local/bin`, signed in by the owner, provider switched on in the mini's T3 (backup `settings.json.bak-muse-20261209`). **Proven:** a `muse-ember-1.1` task started from the MacBook ran there and answered (2026-12-09 18:51) | No Kelvin project in its T3 and no repository: clone to `~/Honey/kelvin` (from `win-pc:/c/kelvin-build/v02.git`, the remote `pcv02`), add it as a T3 project (`t3_project_create`) and pass its `projectId`; copy `~/kelvin-build/pc-sh`. `ssh win-pc` works from the mini. It has 13 GB of disk and about 6 GB of memory free: a few groups, not all of them, and no build |
| Windows PC | linked again by the owner on 2026-12-09 (`b92ce991-4086-4105-b034-d94a48a64b9e`, full access; address `https://mmhv.tail59dec9.ts.net`) | **Ember does not run there.** Muse Code has no Windows build. It is installed and signed in inside WSL Ubuntu (`/home/mukesh/.local/bin/muse`), and a Windows `muse.exe` that forwards to it made T3 list the provider, but the first task failed: "invalid session/start workspaceRoot: expected an absolute path" (T3 sends a Windows path, the Linux program wants a Linux one). The forwarder and the provider entry were removed again | Start no Ember lane on the PC. Claude (Sonnet) and Codex run there natively, so a Sonnet lead can run there; its Ember lanes cannot, which breaks the one-machine rule below, so use the PC for agents only if both Macs are full. No Kelvin project in its T3 either |

- **A group lives on one machine:** its lead, its lanes and their worktrees. The lead merges its lanes locally and pushes `int/<group>` to `pcv02`; the orchestrator fetches it from there.
- Pass the machine as `target.environmentId` of `delegate_task`, and call `orchestrator_capabilities` with that `environmentId` first: start a lane there only when it lists `muse` as able to run a child task.
- Start on the MacBook Pro. Move whole groups to the mini when the MacBook's memory pressure or load shows it (the U groups first: they build on `seat-app2` and need nothing from the MacBook's disk).

## 4. What is run, and by whom

### A lane (Ember, or a Sonnet lead on its own package)

The owner, on the first version of this section: "like only if a lane NEEDS to build, it does." So the default is that **a lane runs nothing**. It writes the code, writes its record and stops; its batch is built once and that is its check.

- It reads `AGENTS.md` and the package once, and does not explore beyond the files the package names unless an anchor is gone.
- **A lane takes a seat only when it needs the answer to go on.** That is the case when:
  1. its package is a fix that is proven by a failure going away (most of track S, the router defects): it reproduces the failure first, then fixes it, and needs both runs;
  2. its package is new logic that it cannot get right by reading (router core, the tool lifecycle, long jobs, the split-view model): it needs the edit and test loop;
  3. other lanes of the same batch build on its types, so a compile error there would stop them all: it checks that its crate compiles before it reports;
  4. it came back from a batch with a failure and has to see the fix work.
- A lane that takes a seat runs the one command that answers its question: a check of the crate it changed, or the test its Proof names, by name. Nothing wider.
- **Screens:** a lane does not build the app to look at its own screen. The batch renders the scenes that its lanes changed, and the lead opens those pictures. A lane that is sent back for a screen gets the picture.
- A test is added only under the bar of `AGENTS.md` "Verification", and only where the package names one. Seeing it fail once (the broken-behaviour check) happens in the batch, or in the lane if it holds a seat anyway.
- It never runs: the full test suite, `cargo check --workspace`, a `cargo xtask` gate, a corpus gate, the full scene sweep, the router suite, any agent (`claude -p`, `bench-ax`, `bench-agent run`).
- It writes its record (section 7), says in it what it ran or "nothing, batch-built", and stops.

### A lead (Sonnet)

- Reads the diff and the lane's record. **Does not re-run what the lane ran and quoted.** It opens the lane's snapshots (cheap) and re-runs one command only when the quoted output does not fit the diff.
- Builds **batches**: when several lanes of its group are ready (aim for four to eight; never wait more than about two hours for a fuller batch), it merges them into the group's integration branch (`int/<group>`), sends that to its seat once, and runs once: the build, the tests those packages name (each new test seen failing once against the unfixed code where the lane did not do that itself), and a snapshot of each scene those packages changed. It opens the snapshots. A failure goes back to the one lane that caused it, with the exact output or the picture.
- Fixes a fault of under about thirty lines itself instead of starting a round trip.
- Hands the batch to the orchestrator: branch, the packages in it, the records.

### The orchestrator

- Merges `int/<group>` into `v02`. Does not rebuild what the seat just built.
- Runs **once per batch day**, on whichever seat is free, on `v02`: `cargo check --workspace --all-targets` and the cheap merge-gate checks (`cargo xtask comments`, `test-bar`, `dead-pub`, `file-size`, `dup-fn`, `swallow`, `theme-check`, `words`, `network-check`, `kicad-cli-check`). One pass covers every batch merged that day.
- Reviews itself only what a package header marks for it, and every screen of the main window and the first run against the pictures in `mockups/`. It samples one package per lead in that lead's first batch (reads the diff and the record; re-runs one command). After that it trusts the lead unless a batch gate fails.

### Long gates

`cargo xtask roundtrip`, `cargo xtask oracle <kind>`, `font-oracle`, the full scene sweep of U0a (all scenes), the router suite, the `xl` boards.

- During the build: only when a batch holds a package whose Proof names that gate, and then only on the files or boards that package touches. Detached on the PC with a log per step.
- On everything: **once**, at the end, in L3.

## 5. The agent benchmark runs once

No package runs a paid agent while the plan is being built. This overrides the Proof sections of A1a, A1b, A5, A7a, A9a, A9c and A9d wherever they ask for a live run, a smoke plan, a daily or nightly plan, or a measurement of one text against another.

- **During the build** those packages are proven without an agent: generators against reference solutions, the grader on fixture boards (with `kicad-cli`), the deny list on fixture text, launch lines and tool lists by test, and a `--dry` mode that goes up to the point of starting the agent and prints what it would run.
- **A5 ships its new text on its design grounds.** Its "measure, then keep or cut" becomes two arms of the one campaign (old text, new text).
- **A9b** (intent verbs, "only where traces show the chain") is decided from the 163 transcripts that exist (`~/kelvin-build/audit/bench-runs/`), not from a new run. If they do not show the chain, A9b waits for the campaign.
- **A9c** builds the gate and the scoreboard; the nightly schedule stays off.
- **The one campaign**, after every package of track A and the rest of the release is merged: first a single job to see that the pipeline works end to end, then the whole plan in one go (all families of A1a and A9d, the arms of A1b, the two texts of A5, the app's launch path of A7a). Before it starts, the orchestrator shows the owner the plan and its expected usage and gets a yes: it spends the owner's subscription.
- The numbers for the README and the site come from that campaign and from nowhere else.

## 6. The router is measured three times, not at every merge

This narrows R1-S2a's "a merge turns red when a green row regresses", R1-gate's three runs and R0d's two.

1. **Once at the start:** the baseline on the untouched tree (R1-S2a's "today" column, R0d's baseline), small and medium boards with three repeats, large with one, `xl` once in the background.
2. **In a lane:** only the rows its package claims, on the boards those rows name. These are seconds to minutes on small boards.
3. **Once per stage:** the whole suite at the sign-off of stage A and again at the sign-off of stage B (R1-gate). A regression found there is traced with `route-bench compare` between the kept records of the batches.

## 7. One record per package, written by its lane

`docs/plans/2026-12-09-release/done/<id>.md`, at most forty lines, no prose beyond what is asked. It is what the lead reads, what the orchestrator merges on, and what the final quality pass starts from, so that nobody has to reconstruct it from a chat.

```
# <id> <title>
Lane: <thread link>   Model: <Ember 1.1 | Sonnet 5.5>   Branch: <name>   Commits: <first>..<last>
Files changed: <count>, <the five largest by lines changed>
Steps done: <numbers of the package's "Work, in order">   Steps not done: <numbers, each with the reason>
Anchors that had moved or were gone: <list, or none>
Ran: <each command, one line, with its result line quoted; or "nothing, batch-built">
Tests added: <name, what it pins, "seen failing: yes">
Scenes rendered and judged: <file paths>, <one line each: meets section 8, or what misses>
Deviations from the package: <list, or none>
Unsure about: <what the lane would want a second pair of eyes on, or nothing>
Lead's verdict: <accepted in batch N | sent back once for X | fixed by the lead: Y>
```

"Unsure about" is the most useful line. A lane that writes "nothing" on a large package is asked once more.

## 8. Reviews: light now, full at the end

- **Now:** a lead accepts a package when its named proof passed, its screens meet the design bar, and its record is complete. It does not ask for rewrites for taste.
- **At the end:** when all 165 are merged and L3 has run, the owner returns to the audit thread ("Pre-Release UX and Autorouter Audit"). That thread goes through all 165 records and diffs, renders every changed screen, and lists what is below the bar. Fixes from that pass are a last, short round. The executing session keeps `done/` complete and leaves the integration branches in place so that pass can start at once.

## 9. Agents: as many Ember lanes as help, no more layers than two

Ember usage is not a limit this week. Coordination is: every agent that is started must be briefed, read and merged, and a lane that waits on a seat or on another lane produces nothing. So:

1. **Two levels only:** orchestrator, lead, lane. A lane starts no agent. A lead starts lanes only on `muse-ember-1.1`. No reviewer agents, no explorer agents, no "second opinion" agents: the package already holds what an explorer would find, and the review is the lead's.
2. **The brief is the package file**, by path, plus the lane's branch, seat and this file. A lead does not retell a package in its own words; every retelling loses something. The brief adds only these sentences: "read `AGENTS.md`, `EXECUTION.md` section 4 and the package in full before any edit"; "find each anchor again by name; if the named function is gone, stop and report"; "run only what `EXECUTION.md` allows a lane to run, and quote the result lines"; "keep polling a long run on the Windows PC in the same turn; do not end your turn while it runs"; "write `done/<id>.md` and stop; do not push, do not merge".
3. **One lane per package; small neighbours share a lane.** A package is not split across lanes. Small packages that touch the same files go to one lane, one after another, instead of several lanes that wait on each other: T3a, T3b and T3c; T2a and T2b; T4a and T4b; U2c and U2d; U3d and U3e; U4g and U4h; S3c and S3e; A6f and A8d; C4 and C6. A lead may bundle further where two packages share their main file.
4. **Start a lane when its package can finish**, not before: its "After" packages are merged or in the current batch. A lane that would only wait is not started. Look at the README's table "Files many packages touch" before starting two lanes on the shell or the keymap.
5. **Results come back as the record file**, not as a long message. A lead's report to the orchestrator is one line per package and the path of the batch.
6. **A lane that failed continues in its own thread** with the exact failure (the owner's standing rule: resume, never restart). After a second failure the lead takes the package or asks the orchestrator; for a router lane that circles, Neon digs and its findings go back to the lane.
7. **No polling of agents.** A completion wakes its parent. A lead ends its turn while it waits; it does not loop on status.
8. **Work that exists is not redone:** the audit reports, `U-screens-map.tsv`, the command inventory, the copy sweep and the transcripts are inputs. A lane that finds itself re-deriving one of them stops and reads it.

I looked for the post on subagents by poteto that the owner named and did not find it on her blog; what I found of hers is the rule set of her `pstack` skills: route bulk work to subagents and keep only summaries in the main thread, brief with file pointers and not inlined context, "you own every subagent's work: review the diff and write your own summary". The rules above agree with those. If the owner sends the link, read it and adjust this section.

## 10. The week of free Ember

The owner's Ember usage is free for about a week from 2026-12-09, and the owner expects the plan to be finished well inside it ("oh we'll be done long before it ends"). Do not ask for the end date; work to finish inside the week.

- Order of starting, within what the dependencies allow: (1) each lead's own Sonnet package, because its group waits on it; (2) Ember packages on the long chains (the window W1A to W5C, the screens after U0f and U1a, the agent surface A2a to A5, the router results R0a, R0b, R0e); (3) the wide, independent Ember work that only needs a seat (the U4 screens, the sweeps, the S packages); (4) everything else.
- The seats set the pace, not the number of lanes. Keep every seat busy with batches; a seat that is idle while lanes wait for a build is the one thing to fix first.
- If the free period ends first, stop starting Ember lanes, let the running ones finish, and ask the owner how the rest is staffed; `AGENTS.md`'s own rules apply again.

## 11. Day 0, before the first lane

1. Read the handoff, `README.md`, this file.
2. Ask the owner two things in one message: whether the gardening lanes of the other thread are merged (do not start on files they still hold, and do not replace `pc-sh` before); how much is free on drive C of the PC and on the MacBook Pro (or read both with `df`).
3. `git status`, `git log --oneline -5`; compare the head with `defff1147`. Commit the plan and the audit copy to `v02` as `hridaya423` (no push).
4. Put the seat version of `pc-sh` in place and try it (section 3). Create the seats by their first build of `v02`, one after another, so that each is warm. Check the three machines of "Where the agents run" and finish what its last column lists for the mini.
5. Run the router baseline (section 6, step 1) detached on `seat-router`.
6. Start the leads whose groups have level 1 packages, each with: this file, the README's section "How the work is staffed", its group's row, its seat, and the sentence that it may start Ember lanes for this plan although `AGENTS.md` says otherwise, with the owner's words from section 1.
7. Create `docs/progress/release-exec.md`: one line per package (state, batch, record path). Report each merged batch to the owner as it lands.
