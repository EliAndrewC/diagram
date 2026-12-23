# Tasks - feature 501, 499's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t35.md`
- `tasks/02-t39.md`
- `tasks/03-t36-to-t63.md`
- `tasks/04-t65.md`
- `tasks/05-t56-to-t79.md`
- `tasks/06-t78.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T85 [kind: local/tooling] a builder past 200,000 tokens of context with no edit made is told so once, with what to do: build one part that compiles, file the rest, hand in (rust/guard/command_rules/src/guards/context_cap_hooks.rs, a notice, no refusal); of 62 sessions of 2026-12-19 to 12-22 at 200,000 or more at their first edit 48 passed the 300,000 cap, against 10 of 259 under 100,000 (docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/results.md), and 491 T35, T36, T44 and 501 T68 stopped with code never compiled
      research: rendering
- [ ] T86 [kind: local/tooling] a light tree's hand-in takes docs/settings/md-size-baseline.jsonl with rows only taken out as documents, as rust/gate/crates/core/src/comment_form/only.rs already does for process-citation-baseline.jsonl: 500 T66, a docs task splitting oversized agent files, was turned back on 2026-12-22 at 07:14Z over that one file, though every split that brings a file within the bar must take its row out; a row added or raised still reads as code; pinned by a test of each
      research: rendering
- [ ] T81 [blocking] [kind: mechanism/tooling] a builder that stops because its task waits on another frees its tree and has the wait written on its queue line: the part of T68's line T68 did not build (501 T25 held b6 for a wait on T01, 2026-12-22). One command from the builder's own tree, make builder-done T= F= WAITS="T<n>", beside ALREADY_BUILT=: the work kept as rust/gate/crates/task_tree/src/builder_tree/back.rs's turned_back keeps a light tree's, under an event of its own that back_of reads and light::Lights does not, so the next handout starts with it; the wait written on the feature's queue.txt as make queue-add writes it and committed onto staging as rust/gate/crates/land_hand_in/src/hand_in/already_built.rs's onto_staging commits a withdrawal; the tree freed last, so a lost swap leaves it held with its work; common-end.md says when a builder runs it; first settled: whether the ranking reads a wait staging holds before the coordinator's tree does (rust/guard/shared/queue/src/builder_queue/elsewhere.rs, staging_start.rs)
      research: rendering
      folded in: [kind: mechanism/tooling] from 501 T91: a hand-in stopped on lost swaps alone, its builder gone, has nobody to run it again - the runner never briefs again a task whose builder reported its hand-in refused (rust/guard/shared/queue/src/handout/idle/stopped.rs), so 491 T58's work (41 files) waited for the session on 2026-12-22; run it again from its kept commit (refs/l7r/hand-in-work/<feature>-<task>) with no builder, its tree released; first count such stops over two days with T91 live (501-t75-carry-span/carry.sh, 'stopped at 4 lost', 19 in the two days before): none, not built
- [ ] T88 [kind: local/tooling] two tests red under load and green alone, met in one make builder-checks of 501 T68 at load average 50 to 107 (2026-12-22): guards::pool_idle_hooks::starting::tests::a_watchdog_that_wakes_during_the_stop_is_restarted_by_its_entry (rust/guard/session/src/guards/pool_idle_hooks/starting/tests.rs:214, a watchdog of sleep 0.6 raced by 5 s polls, Held where Quiet was due) and backup::tests::a_cleanup_lock_held_a_moment_past_the_call_is_waited_for_and_the_entry_cleared (rust/gate/crates/land_base/src/backup/tests.rs:223, None unwrapped); each waits on the event it needs, not on a fixed time; the red outputs stand in /diagram/.git/l7r-events/rust-failed/1797929183-rust-guard-session-2008348.txt and 1797941079-rust-gate-crates-land_base-3128103.txt
      research: rendering
- [ ] T87 [kind: mechanism/tooling] a make hooks-test ended by a signal with no red suite and no other red in the attempt names no unit, so the batch still takes the road of a red the record does not hold (a halving or bisection) though the signal is no change's fault: rust/gate/crates/lane_batch/src/run/fixup.rs not_whole returns on empty units, attempt.rs reds_of; wanted: the gate asked once more (left by 501 T77)
      research: rendering
- [ ] T95 [kind: local/tooling] make land's refusal outside the lane's tree and its thin-reason refusal give LAND_HERE_OK for any work the lane cannot land (rust/gate/crates/land_run/src/route.rs, rule: 'say why the lane cannot land', 'Only where the lane itself cannot land', '<why the lane cannot>'; pinned at route/tests.rs:86), where LANDING_ONLY_IN_LANE.escape_for_lane_failure gives it for the lane's own failure alone (461 plan D11; 500 T95, whose feature is at its task cap: 5 of the escape's 7 occasions were another case); word all three as the card does, '<how the lane is failing>'
      research: rendering
