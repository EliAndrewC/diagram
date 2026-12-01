# Tasks - feature 465, the lane's follow-ups: the follow-up defects and findings of features 461 and 464

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-004), `request.md`; features 461's and 464's `tasks.md`, `plan.md` and `request.md`, which the
moved tasks come from.

No task is here yet. A task moved from 461 or 464 keeps its old id in its line (`(461 T<n>)`, `(464 T<n>)`); a new filing goes
through `make task-add F=465`.
- [ ] T14 465's plan-done.md holds the hand merge e24b28c711's interleaving: lines 88-97 stand '### T09 (why)', '### T05 (why)', T05's body, '### T09 Approach', '### T05 Approach' - T09's section has no body of its own and its Approach heading sits inside T05's section, so make plan-section T=T09 and T=T05 print a mangled section; rewrite the two sections whole from bb8f56e61c (T09) and 55ca467426 (T05), each after its own lead-in mark (found by 465 T13)
      research: rendering
- [ ] T16 lane-53's tier review findings f88 (redo), f89 and f90 (edge), on the batch of 461 T236/T248 and 465 T11-T14 that reached main by the direct route at ~07:45Z 2026-12-01 before a fix-up: each finding and its suggested fix in .git/l7r-lane/reviews/lane-53.reply.md; fix each red-first or restate its claim (464 T124), naming each outcome
      research: rendering
- [ ] T17 rust/guard/shared coverage red on staging's tip 12af4f846e (found by r93, not in lane-52's named crates): lines no test reaches - lane_log.rs 488-489 (answered_on_main), lane_log/tests.rs 545-547, lane_wake/heartbeat.rs 176-193 (record_shown, reached only from the guard crate's tests), speckit/archive/merge.rs 277, merge/flat.rs 34 57 117 130 133 137, merge/tests.rs 241 277; add the crate's own tests, behavior unchanged
      research: rendering
