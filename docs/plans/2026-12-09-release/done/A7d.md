# A7d The run in the app: what the agent is doing, apply and review at the end, undo the run
Lane: thread:delegated-task:command%3Amcp%3Aecd49ecc-e32f-4985-8129-a149e4b0dc7a%3Adelegate-task%3Ab1c55ec4-988d-4f69-9ade-72cf29d16c1d   Model: Ember 1.1   Branch: t3/a7d   Commits: 0ffa8cbca..TBD
Files changed: TBD
Steps done: 1, 2, 3, 4, 5, 6   Steps not done: none
Anchors that had moved or were gone: none gone; agent_call attach.rs:366, settle_proposal attach.rs:722 (now later), presence agent.rs:34, history entries history.rs:38, StopAgent keymap.rs:1012
Ran: TBD
Tests added: TBD
Scenes rendered and judged: none by the lane (lead renders); new scenes agent-presence (why pill, pic_programmer board), agent-run (12-step card), agent-run-stale (person changed), agent-run-dark; narrow width is the same scenes at a small size
How the safety rules hold:
- Default Review: AgentMode::default is Review (model.rs); Conversation.mode defaults to it (store.rs)
- Only the person sets the mode: agentbar::set_mode is called only from the segmented control in agentbar/view.rs; it writes doc.agent.mode and the conversation store; no tool schema or verb names it, and agent_call strips any incoming `why` (not mode) before dispatch
- Apply only in memory: edit and legacy command calls auto-apply only when in_memory_only (attach.rs: no Effect, no given file argument); parked execute/plugin commits auto-apply only when the run wrote no files and has no reach (plugin manifest reach permissions, or execute at level all); save becomes a proposal (Change::Save); vcs, project, render-save and plug-in file writes keep their Review behaviour
- Level first: admit_agent runs in agent_call before every dispatch, including the auto-apply paths; test apply_then_review_refuses_what_the_level_refuses_before_applying
Deviations from the package:
- No before/after picture on the run card: changes::since(Disk) and the changes picture measured 13.8 s and 22 s on the jetson board (A7b), so the card shows counts and lines held from the applied steps and never calls them on a frame
- The history line groups by the engine run id: history_entries now also returns it (core/mod.rs)
- why is in the do schema (cli surface.rs) and is stripped again by the local cli inner closure and by the app before any strict parse; the lane did not build kelvin-cli (seat ruling), the batch does
Unsure about: a stored ApplyThenReview from an earlier session takes effect for an external agent on its first call (follow_project loads it lazily); a run touched by another agent keeps the card text about the person's change while Undo run still stops there with its own words
Lead's verdict:
