# Tasks - feature 465, the lane's follow-ups: the follow-up defects and findings of features 461 and 464

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `spec.md` (FR-001 to FR-004), `request.md`; features 461's and 464's `tasks.md`, `plan.md` and `request.md`, which the
moved tasks come from.

No task is here yet. A task moved from 461 or 464 keeps its old id in its line (`(461 T<n>)`, `(464 T<n>)`); a new filing goes
through `make task-add F=465`.
- [ ] T08 the tier review of batch lane-50: finding f85 (scope, left open by the fix-up 05e00b3437, stops: no; carried, 464 T124) - T04's task line ends "then tick 464 T71 and T130", but the change only lifts the refusal and both boxes are still open on HEAD and on staging. Nothing in the record will tick them. The lane ticks only a `done` line that carries `handed_in` (direct.rs step 4, and a landing's tick), and r75's `done` line (7a4c2848d7, `repair_of` r75, `base` staged) has no `handed_in`. So when this lands, the lane ticks 465 T04 and leaves 464 T71 and T130 open for good. Fix: run `make tick` for 464 T71 and T130 from a tree at staging's tip once ed71f57c09 is on main, either as this task's own tick commit or as an owed line that 465 T04 waits on. Do not close T04 with them open.; the check: The restatement takes the tick out of 465 T04, but nothing replaces it yet. The commit says the tick of 464 T71 and T130 "is owed as its own task" and that "the session files it", and no such task exists anywhere: staging b4c5a159ce, origin/staging edffe7970d and HEAD hold no line for it, and 464 T71 and T130 are still open on staging. f85 asked for exactly this not to happen ("Do not close T04 with them open"), and now T04 can close with nothing left to tick them. This is also not the kind of restatement constitution XIV allows: two tasks that can never be ticked is a wrong outcome, not a mismatch between a task's wording and working behavior. Fix: the session runs `make task-add F=465` for "tick 464 T71 and T130 from staging's tip once ed71f57c09 is on main", and 465 T04's restated line names that task's id, before T04 is ticked.
      research: rendering
- [ ] T09 tick 464 T71 and T130 once 465 T04's change is on origin/main: their hand-in was ejected and answered by integrate repair r75 (7a4c2848d7, on main), and 465 T04 lets a landed or answered integrate repair release its tasks' ticks - the tick split out of T04's line by lane-50's fix-up r88 (review f85)
      research: rendering
- [ ] T10 lane-50's fix-up check finding on 05e00b3437 (r88): rust/gate/crates/rustc tests/target_lock.rs asserts only is_some() where it means the ceiling notice - assert the notice's text and timing, so a wrong notice fails (.git/l7r-lane/reviews/lane-50-fixup.reply.md)
      research: rendering
