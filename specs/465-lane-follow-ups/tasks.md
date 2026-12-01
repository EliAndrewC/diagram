# Tasks - feature 465, the lane's follow-ups: the follow-up defects and findings of features 461 and 464

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-004), `request.md`; features 461's and 464's `tasks.md`, `plan.md` and `request.md`, which the
moved tasks come from.

No task is here yet. A task moved from 461 or 464 keeps its old id in its line (`(461 T<n>)`, `(464 T<n>)`); a new filing goes
through `make task-add F=465`.
- [ ] T10 lane-50's fix-up check finding on 05e00b3437 (r88): rust/gate/crates/rustc tests/target_lock.rs asserts only is_some() where it means the ceiling notice - assert the notice's text and timing, so a wrong notice fails (.git/l7r-lane/reviews/lane-50-fixup.reply.md)
      research: rendering
- [ ] T11 [bugfix] a batch's frozen snapshot (FR-004) keeps a tasks.md or archive defect the session fixed on staging after the snapshot was cut: lane-50 (snapshot 3b5b56ba21) stopped at attempt 5 on push-checks 'task id T168 is taken (031-T168-T168)' - the duplicate archive part removed from staging at ~05:15Z 2026-12-01 - and could never pass; spec/archive-only defects of a snapshot take the fix from staging's tip (as 461 T240's tasks.md merge driver does for merges), or the batch is ended as superseded once develop carries its changes clean
      research: rendering
- [ ] T12 [bugfix] a hand-in whose done ref exists but whose commit never reached staging: 461 T236 (refs/l7r/done/461-T236 1a0adc863f) and T248 (ef56e44934) were reported handed in on 2026-11-30/12-01 yet neither commit is an ancestor of staging, develop or main, so 461 stayed open with nothing in the lane - find where builder-done records the ref without moving staging (a hand-in conflict, a build-half's staged hand-in, a lost swap) and make it either land the commit on staging or refuse loudly; and a check that every done ref's commit is on staging
      research: rendering
- [ ] T13 [bugfix] the archive merge rule (464 T133, 465 T05/T06) leaves a new feature's top-level tasks-done.md and plan-done.md to the merge's own resolution: 465's two sides (the lane's ticks of T01-T03 on main, the session's tick of T09 on staging) conflicted at the sync of ~06:30Z 2026-12-01 and stopped it until the session united them by hand - union both sides' entries in the unarchived done files as the rule does archive parts
      research: rendering
- [ ] T14 465's plan-done.md holds the hand merge e24b28c711's interleaving: lines 88-97 stand '### T09 (why)', '### T05 (why)', T05's body, '### T09 Approach', '### T05 Approach' - T09's section has no body of its own and its Approach heading sits inside T05's section, so make plan-section T=T09 and T=T05 print a mangled section; rewrite the two sections whole from bb8f56e61c (T09) and 55ca467426 (T05), each after its own lead-in mark (found by 465 T13)
      research: rendering
- [ ] T16 lane-53's tier review findings f88 (redo), f89 and f90 (edge), on the batch of 461 T236/T248 and 465 T11-T14 that reached main by the direct route at ~07:45Z 2026-12-01 before a fix-up: each finding and its suggested fix in .git/l7r-lane/reviews/lane-53.reply.md; fix each red-first or restate its claim (464 T124), naming each outcome
      research: rendering
