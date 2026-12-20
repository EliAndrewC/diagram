# Tasks - feature 495, a further successor claimed by make task-move (489 D9)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t15.md`
- `tasks/03-t18-to-t55.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T58 [kind: local/tooling] PLAN_LINTED_BEFORE_REVIEW: the code disagrees with the decision's text, which stands (process-drift in T52's close-out): rust/gate/crates/task/src/task_add.rs::lacks_red_exit#PLAN_LINTED_BEFORE_REVIEW - line 151 looks for make arbiter-ask alone, and only on item 6's first line, where the decision says make budget-change passes too and the lint reads the whole item; fix: code; effect: make task-add warns of a missing red exit on a section that make decide and make plan-delta pass
      research: rendering
- [ ] T63 [kind: local/tooling] The shared reader of a command's writes does not know git stage, git add's other name: GIT_WRITES in rust/guard/shared/records/src/tree/git.rs lists 17 verbs and not stage, so a git stage run in the mirror is no write to the guards that read it where the same git add is one, and CONFLICT_MARKERS_NEVER_STAGED takes a git stage to follow every change of the command (found by reading in 495 T19, 2026-12-19); add it, red-first, and take the git stage half of that decision's gap out of its card
      research: rendering
- [ ] T67 [kind: local/tooling] the close-out workflow says 'recorded' though its filing was refused, and its figures step is what gets it refused: (1) .claude/workflows/close-out.js returns its last line with the filing's line in it and never reads the step's ok, so trial 9 (T62, wf_acf6618e-f52, 2026-12-20) ended 'recorded' with staging unmoved, its figures and claims record left in the paperwork tree; stop there as the ledger and figures steps do, the refusal quoted; (2) the figures step writes docs/records/measurements/<date>/citation-trials/, which the audit-register check refuses until an audit entry names that path, so the first close-out of each date is refused; have the step add the trial's line to docs/process/audits/citation-trials.md, and take the trial's number from the task line, not from the last file (it wrote trial 8 for 9)
      research: rendering
- [ ] T68 [kind: local/tooling] [procedure: process-decision-conversion] conversion trial 10 of at most fifteen: `LANE_HOLD_RELEASED` (the GM, 2026-12-19: up to fifteen trials, one at a time, the fixes in between): its old-layout decision converted to the new format by the conversion procedure, its rule sites cited in the bare rule form, the pool-idle row its decision.md still carries whole settled as T05 says; measured as trial 9 was (docs/records/measurements/2026-12-20/citation-trials/RUST_FORMATTED_ON_COMMIT.md), with its context at the first write of CLAUDE.md and at the hand-in; successful if it leaves no obvious problem to fix and no obvious improvement to make
      research: rendering
- [ ] T72 [kind: local/tooling] builder-confine misses a write whose path is built from shell variables in a loop: 495 T68's builder wrote four files under /tmp by such a loop on 2026-12-20 unrefused, and was then refused their deletion by plain path; judge the loop's write as the plain one is, or say in the refusal of the deletion where such a file goes
      research: rendering
- [ ] T73 [kind: local/tooling] a procedure task cannot close a task it absorbs: make builder-done refused ALSO=T05 from 495 T68 on 2026-12-20, its tick wanting a 'Built here:' line in a plan section that a procedure task does not have, so the session closed T05 by hand as withdrawn; take the line from the procedure task's report or hand-in message, and name the way in the working checklist
      research: rendering
