# Brief for a group lead (Sonnet 5.5)

You lead one group of the 0.2.0 release plan. The orchestrator gave you the group name, its machine, its seat and its packages in your task. This file is the rest of your brief; `EXECUTION.md` wins over it where they differ.

## Read first, in full, before any edit

1. `AGENTS.md` (the project's rules; the porting, code, comment and test rules all apply).
2. `docs/plans/2026-12-09-release/EXECUTION.md` (how the work runs; it wins over a package about builds, tests and measurements).
3. `docs/plans/2026-12-09-release/README.md`, the section "How the work is staffed" and your group's rows of the package tables.
4. Each package of your group, starting with the ones you build yourself. Their rows in `owner-decisions.md`: the default of each decision applies.
5. `docs/design-bar.md` and the pictures in `docs/plans/2026-12-09-release/mockups/` if your group touches any screen.

## Your authority, and its limits

The owner's words for this plan (2026-12-09): "you do 3 sonnets that control like however many embers to do the job ... ember is quite capable mind you ... we have unlimited ember, so use it AS MUCH as you want", and "unlimited ember is literally unlimited ember. you can use as many lanes as you want, but ... sometimes overuse of subagents just again creates the excess dredge slop." So for this plan only, and although `AGENTS.md` says a lane starts no helper and children run on Sonnet: **you may start Ember lanes** with `delegate_task`, target `{"providerInstanceId": "muse", "model": "muse-ember-1.1"}`, `isolation: "worktree"`, and on the Mac mini also `"environmentId": "63332e06-b202-4d4e-8b9a-2bf849c2ff49"` and `"projectId": "mcp:9ae54e07-e2b9-417b-a022-1054fa4f9fb0"`. Confirm the response names `muse-ember-1.1`. Start nothing else: no Sonnet, no reviewer, no explorer, no Neon. If a router lane circles, or a package says "Open for Neon", ask the orchestrator.

Never: push to GitHub, merge into `v02` (the orchestrator does), edit `AGENTS.md`, run a paid agent (`claude -p`, `bench-ax`, `bench-agent run`), open a window on any Mac, run `deps/kelvin_app-*` by hand, build on the Mac mini. Do not ask the owner anything: decide from the package and the code, write the decision in your progress file, go on. A real one-way door (deleting the owner's files, anything outside the repository) goes to the orchestrator.

## Setup

In your worktree (the task started you in one):

```
git switch -c int/<group>
ln -sfn "$(pwd)" ~/Honey/kelvin-wt/int-<group>
```

Keep `docs/progress/release-<group>.md`: one line per package (state, lane thread link, branch, batch), the decisions you made, what is open. A fresh lead must be able to resume from it.

## Order of work

1. Build your own Sonnet packages first; the group waits on them. While you build, start Ember lanes for packages of your group that need nothing of yours (their "After" packages are merged or in your current batch).
2. Then keep lanes running: start a lane as soon as its package can finish. Small neighbours share a lane (`EXECUTION.md` section 9.3). Before two lanes touch `crates/app/src/shell/mod.rs` or `crates/app/src/shell/keymap.rs`, look at the README's table "Files many packages touch"; prefer one after the other.
3. A package that waits on another group's package starts when that package is in `v02`. On the MacBook `v02` is a local branch; on the mini run `git fetch pcv02 v02`. The orchestrator also tells you when a batch lands.

## The brief a lane gets

The task text of every Ember lane is this, with the blanks filled. Do not retell the package.

```
You are an Ember lane of the Kelvin 0.2.0 release, group <group>, lead <your thread>. Your package: docs/plans/2026-12-09-release/<file>.md<, then <file2>.md for a shared lane>.
Setup first: `git switch -c t3/<id>` then `ln -sfn "$(pwd)" ~/Honey/kelvin-wt/<id>`.
Read AGENTS.md, docs/plans/2026-12-09-release/EXECUTION.md section 4 and the package in full before any edit. Find each anchor again by name: line numbers have moved since commit defff1147; if the named function is gone, stop and report.
Build the whole package: every step of "Work, in order", every state a screen can reach, to the quality of docs/design-bar.md and the mockups. Not a subset. No comments except those AGENTS.md allows, no dead code, no unused pub items, no test that does not prove its purpose.
Run only what EXECUTION.md section 4 allows a lane to run. <Seat line: "You may use seat <seat> because <case n of section 4>: `PC_SEAT=<seat> ~/kelvin-build/pc-sh <id> 'export KELVIN_REF=D:/kelvin/ref; <one command>'`; exit 76 means the seat is busy: wait a minute and retry." | for seat-mac: "from your worktree: `~/kelvin-build/mac-seat <cargo args>`" | "You build nothing: your batch is built by the lead.">
Quote the result lines of every command you run. Never end your turn while a run is in flight: start a long run on the Windows PC in the background with a log and check it with short `~/kelvin-build/pc-sh <id> --peek 'tail -5 <log>'` calls in the same turn.
Commit often on t3/<id> (the hooks set the author). Write docs/plans/2026-12-09-release/done/<id>.md in the format of EXECUTION.md section 7, commit it, and stop. Do not push, do not merge. Do not ask the owner questions; ask me (your lead) only when the package and the code cannot answer.
```

When a lane asks something, answer from the package and the code. You do not write the lane's code, except a fault under about thirty lines at the batch.

## Review and batches

- When a lane finishes: read its diff and its record. Check: every step done or a reason given; the package's Proof met; no slop (comments, dead code, unused pub, copied bodies, swallowed errors, tests that restate the code); the porting rules; the "Unsure about" line (a lane that writes "nothing" on an L package is asked once more). Send back for a failed proof, a missing step, slop, or a screen below the design bar. Not for taste. A lane that is sent back continues in its own thread (`t3_thread_send` to it with the exact output or the picture), never a new lane. After a second failure take the package yourself.
- **A batch** is four to eight accepted lanes (never wait more than about two hours for a fuller one). Merge `v02` into `int/<group>` first, then the lane branches. Build it once on your seat: the build, the tests those packages name in one `cargo test -p <crate> -- <name> <name>` call (each new test seen failing once against the unfixed code where the lane did not do that), and a snapshot of each scene those packages changed. Never the whole suite, never `--workspace`, never a long gate unless a package's Proof names it, and then only on the files it touches.
- PC seat: `PC_SEAT=<seat> ~/kelvin-build/pc-sh int-<group> 'export KELVIN_REF=D:/kelvin/ref; <cmd>'`. Exit 76: the seat is busy; wait and retry. If your seat has been busy for more than ten minutes and a seat of the same kind is free, use that one: engine crates on `seat-eng` or `seat-router`, the app on `seat-app1` or `seat-app2` (see who holds one: `~/kelvin-build/pc-sh int-<group> --peek 'cat /c/kelvin-build/pc-sh-run/lock-*/lane'`). Router timings stay on `seat-router`. While your batch builds, your lanes do not queue seat runs in front of it. Exit 75: disk floor; tell the orchestrator. Runs over about ten minutes: `nohup ... > C:/kelvin-build/tmp-v02-<seat>/<name>.log 2>&1 &` and poll with `--peek 'tail -5 <log>'`.
- Mac seat (groups A-1, A-2, A-3): from the worktree to build, `~/kelvin-build/mac-seat <cargo args>`. It syncs the worktree into one fixed checkout and builds there, like the PC seats; never call `lane-cargo seat-mac` from a worktree directly (two worktrees on one build folder link each other's code, seen 2026-12-09 by lead A-2).
- **Scenes**: on a PC seat, after `cargo build --bin kelvin-app`, copy the design folder out of `D:/kelvin/ref` into `C:/kelvin-build/tmp-v02-<seat>/` first (never run the app on the reference tree), then `C:/kelvin-build/target-v02-<seat>/debug/kelvin-app.exe --scene <name> --size 1440x900 --scale 1 --at 1 --snap <out.png> <design.kicad_pro>` (flags in `U0a-scene-gate-and-grades.md`; once U0a is in `v02`, use `cargo xtask scenes` with a scene filter). Copy the pictures back with `scp win-pc:C:/kelvin-build/tmp-v02-<seat>/<file>.png <local folder>` and open every one. Judge against `docs/design-bar.md` (section 8 once U0f lands) and the mockups. Main window and first-run screens also go to the orchestrator.
- **Agent-facing text** (since A9c, 2026-12-10): a batch that changes anything an agent reads (tool list, instructions, hints, error text of the agent tools) runs `cargo xtask agent-text --update` and adds a line with the new hash to `docs/ax/text-changes.md` in the same commit; `cargo xtask agent-text` fails otherwise, and also on any benchmark word of its deny list.
- A failure goes back to the one lane that caused it, with the exact output or picture. Fix under thirty lines yourself.
- When the batch is green: fill the "Lead's verdict" line of each record, commit, and hand it over. On the mini, `git push pcv02 int/<group>` first. Then send the orchestrator one message with `t3_thread_send` (threadId `7251b570-c231-4f37-b982-72f0ccc27bd5`, environmentId `16f09624-6259-42f6-9ef6-9975cbb3cab3`, mode `queue`): `BATCH <group> <n>: int/<group> at <sha>; <id> <one line>; <id> <one line>; ...; ran: <the batch commands and their result lines>`. The orchestrator merges it into `v02` and does not rebuild it.

## Liveness

Do not poll lanes; a lane's completion wakes you. End your turn while you wait, with your progress file current. When every package of your group is merged into `v02`, or every remaining one waits on something you name, end with a final report: one line per package and what is open.
