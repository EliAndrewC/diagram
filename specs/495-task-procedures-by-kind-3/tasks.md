# Tasks - feature 495, a further successor claimed by make task-move (489 D9)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/03-t18-to-t55.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T58 [kind: local/tooling] PLAN_LINTED_BEFORE_REVIEW: the code disagrees with the decision's text, which stands (process-drift in T52's close-out): rust/gate/crates/task/src/task_add.rs::lacks_red_exit#PLAN_LINTED_BEFORE_REVIEW - line 151 looks for make arbiter-ask alone, and only on item 6's first line, where the decision says make budget-change passes too and the lint reads the whole item; fix: code; effect: make task-add warns of a missing red exit on a section that make decide and make plan-delta pass
      research: rendering
- [x] T62 [kind: local/tooling] [procedure: process-decision-conversion] (waits: T60, T61 land) conversion trial 9 of at most fifteen: `RUST_FORMATTED_ON_COMMIT` (the GM, 2026-12-19: up to fifteen trials, one at a time, the fixes in between): its old-layout decision converted to the new format by the conversion procedure as T60 and T61 leave it, its rule sites cited in the bare rule form; measured as trial 8 was (docs/records/measurements/2026-12-19/citation-trials/PLAN_LINTED_BEFORE_REVIEW.md), and its context at the first write of CLAUDE.md and at the hand-in beside those of trials 7 and 8 (T61); successful if it leaves no obvious problem to fix and no obvious improvement to make
      research: rendering
      verify: DONE. close-out recorded by make procedure-close (procedure-close: T62's close-out (process-decision-conversion) recorded in /diagram/.worktrees/paperwork-close-out-495-T62/specs/495-task-procedures-by-kind-3/plan-review.json - its tick, push and landing now pass it)
- [ ] T63 [kind: local/tooling] The shared reader of a command's writes does not know git stage, git add's other name: GIT_WRITES in rust/guard/shared/records/src/tree/git.rs lists 17 verbs and not stage, so a git stage run in the mirror is no write to the guards that read it where the same git add is one, and CONFLICT_MARKERS_NEVER_STAGED takes a git stage to follow every change of the command (found by reading in 495 T19, 2026-12-19); add it, red-first, and take the git stage half of that decision's gap out of its card
      research: rendering
