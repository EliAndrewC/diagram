## 2026-08-25: the number claim passes alone (133 FR-006)

- **Weighed**: a feature in progress landing nothing at all, or with one exception for its own `specs/` directory (the GM's ruling:
  `specs/133-reference-hamlet-acceptance/gm-request.md`, "2026-08-25, after the skeleton was pushed to main - the GM on the routes").
- **Rejected**: no exception: the GM kept it, the number claim being how sessions at work together see a number taken.
- **Taken**: `spec_claim_passes`, for that feature's own directory and nothing beside it. The table this decision was converted from said
  the claim "always passes", which was wider than the ruling and than the code, whose exception has read so since that day (commit
  cd7e345616).
- **Reopens**: unexplained: 133 names none.

## 2026-10-10: a spec that waits on an open feature holds its ticks (375 T07, plan D18)

- **Weighed**: unexplained: 375's plan D18, which lands a feature by batches and keeps it open between them, adds that a later
  spec that must wait declares `**Waits on**: 375`, and `make tick` refuses a task of it while 375 is open, so 374's first
  task waits for the last batch. D18 weighs no other place for the hold, the landing included.
- **Rejected**: unexplained: D18 records no option rejected.
- **Taken**: `waits_on_holds_ticks` (375 T07, landed in 375's batch 1, commit 9b287181a6).
- **Reopens**: unexplained: D18 names none.

## 2026-10-20: only the task being worked holds a landing (405 T32)

- **Weighed**: every open box of a feature in progress holding its landing, a box let through by a `[lands-open]` mark or a
  plan's `**Lands open**:` line, against the feature's active task alone holding it while open (the GM's ruling of
  2026-10-20, named by 405 T32).
- **Rejected**: the lands-open line and marks: a bookkeeping review the GM ruled would slow landings (his ruling of
  2026-10-20, as `specs/405-engine-findings-from-385/landing-analysis.md` records it), about 4 min of T12's landing with the
  step-back it ran into; a `[lands-open]` mark is text since and `make tick` no longer refuses one.
- **Taken**: `active_task_holds`, asked at the push before its slower checks (405 T34); `spec_claim_passes` kept beside it.
- **Reopens**: the hold refuses the push of more than 2 of the last 100 handed-in tasks' lane batches (a GUESS).

## 2026-11-21: a task ruled ready lands beside the mark's (451 T101)

- **Weighed**: moving the one started mark by hand at each landing, as was done to land T81, T88 and T93, refused on 2026-11-21 as held by
  a task started 61 s before (451 T101's plan section), against `make land` ruling each of its tasks ready beside the mark's task.
- **Rejected**: the mark moved by hand: rolling dispatch would need it at every landing (451 T101's line).
- **Taken**: `ready_beside`; its reason is `why.md`'s.
- **Reopens**: unexplained: 451 T101 names none.

## 2026-11-25: a started mark per task (451 T254)

- **Weighed**: one started-task mark per clone against one per task, another tree's started task holding a push only where
  the delta carries its edits.
- **Rejected**: one mark per clone: in the parallel trials of 2026-11-25 a second builder's start overwrote the first's and a
  push of one task was refused while the other was started, the mark moved by hand for every landing (451 T254's line).
- **Taken**: `active_task_holds` as it reads now, this tree's own started task holding whatever the delta carries; the GM approved it
  before the first port batch at three builders (451 T254).
- **Reopens**: unexplained: 451 T254 names none.
- **Measurements**: the lane's batch logs, for the hold's refusals at their push.
  - `measurements/results/2026-12-21T12-30-40Z/`: 0 of 457 lane batch logs (2026-12-03 to 2026-12-21) carry the refusal.

## 2026-11-27: the ready ruling and the ticks read for the landed feature alone (451 T432, T479)

- **Weighed**: `L7R_LAND_READY` and `L7R_LAND_TICKS` exempting a started task in every feature's directory against the landed
  feature's alone, the one `SPECIFY_FEATURE` names.
- **Rejected**: every feature's: another feature the delta touches, with a started task whose edits it carries, would pass the push once
  the landing was ruled ready (451 T432), and a landing of 449's T5 would un-hold 451's started T5 (451 T479). Both were found by reading
  the code.
- **Taken**: `ready_beside` and `landing_own_tasks` as they read now.
- **Reopens**: unexplained: 451 T432 and T479 name none.

## 2026-11-27: a mark whose tree is gone (451 T437)

- **Weighed**: keeping a started mark whose tree no longer exists until its task lands, against reading it as no start.
- **Rejected**: keeping it: `make task-unstart` would refuse it with a `make -C` that cannot run, `make task-withdraw` would refuse the
  task as started, and another tree's push would be held where its delta carried the task's edits (451 T437's line: found by reading, no
  case observed).
- **Taken**: `active_task_holds` reads a gone tree's mark as no start.
- **Reopens**: unexplained: 451 T437 names none.

## 2026-11-28: several features' ready groups in one push (461 T101)

- **Weighed**: a landing of several features telling the push one feature's ready ruling, against naming each other group's
  tasks as `<feature>:<task>` in `L7R_LAND_READY`.
- **Rejected**: one feature's ruling: a second ready group was held for the next landing for the variables' sake alone (461
  T101's plan review, round 1, as `groups.rs` records it).
- **Taken**: `ready_beside`'s `<feature>:<task>` form.
- **Reopens**: unexplained: 461 T101 names none for this form.

## 2026-12-01: a filing holds back what the landing would refuse (468 T13)

- **Weighed**: filing a feature's drafts onto `staging` and leaving the landing to refuse them, against holding the directory
  back at `make file-staged` until its spec records FAITHFUL.
- **Rejected**: filing them: lane-67 stopped on the Affects lines and lane-68 on the Review history of the session's own filings of
  drafts, every batch stopping on its first pass (468 T13's line).
- **Taken**: `filing_holds_back`.
- **Reopens**: unexplained: 468 T13 names none.

## 2026-12-07: a closing held where it is filed, and the filing tree keeping what is held (477 T34, T41, T44)

- **Weighed**: asking what closing owes first at the lane's push, against asking it where the closing is filed; and, for a
  held directory, the filing tree left at its own commit against that tree merged under `staging`'s new tip.
- **Rejected**: the push alone: 449's closing report went spec-only through the filing, and lane-254's push refused the whole
  batch, nothing ejected (477 T34); the tree at its own commit: the next filing conflicted on the held spec.md (477 T41),
  and a filing from a held tree did so too (477 T44).
- **Taken**: `filing_holds_back` holds a closing that owes, and the held directory stays the filing tree's. The closing check's worktree took
  3.4 s to add on 2026-12-06's repository of 23,403 files (477 T34's commit `a4cc620cd5`).
- **Reopens**: unexplained: 477 T34, T41 and T44 name none.

## 2026-12-12: a reviewer note pointing into a held directory (477 T415)

- **Weighed**: judging the reviewer notes' coverage on the merged commit before the hold-back, against the commit `staging`
  actually moves to, a note or ledger row pointing into a held directory held with it.
- **Rejected**: before the hold-back: check-2409 and check-2411 both went red on a note pointing at 485's held request.md,
  ejected twice (477 T415's line).
- **Taken**: `filing_holds_back` holds such a note.
- **Reopens**: unexplained: 477 T415 names none.

## 2026-12-20: the filing's hold-back recorded here (490 T25)

- **Weighed**: `make file-staged`'s hold-back, recorded by no ident, as a rule of `COORDINATOR_ONLY_ORCHESTRATES.filings_own_files`,
  of `SPEC_REVIEWED_BEFORE_BUILD`, or of this decision.
- **Rejected**: `filings_own_files`, which says which of the session's files a filing commits, not which feature's work may
  stand on `staging`; `SPEC_REVIEWED_BEFORE_BUILD`, which covers one of the hold's reasons (the spec verdict), not an Affects
  problem or a closing that owes.
- **Taken**: this decision's `filing_holds_back`: as a push lands only a feature's finished work, a filing carries to `staging` only what
  the landing would take.
- **Reopens**: unexplained: 490 T25 names none.

## 2026-12-21: every row a spec-only filing can trip, held at both branches (501 T32)

- **Weighed**: the plan gate's row alone added to the hold-back, against every row of the landing's first pass that reads a feature
  directory; and those rows asked of `staging` alone, against `develop` too; and, for a check that reads the whole tree, a directory held
  back, against the filing stopped.
- **Rejected**: one row at a time: the others can stop a batch as the plan gate did, spec-lint being red in 20 lane runs, a GM question in
  8 and a pointer in 2 (501 T32's plan section, the lane's log and attempt logs read 2026-12-21). `staging` alone: a filing laid onto
  `develop` leaves behind what a hand-in put on `staging`, its plan review among it. The whole push table run in a checkout of each
  filing: tens of seconds (the same section, which gives no exact figure), at each `make task-add`. A directory held for a check of the
  whole tree: its finding names no one directory. Leaving out the rows no filing had yet tripped (process idents, GM attributions, money):
  one filing that takes away a file they read would refuse every batch after it. Holding a filing from `develop` for an ident's stale
  `refs.json`: a close-out's fix round would not find its line there (519 T38 lays a copy instead).
- **Taken**: `filing_holds_back` names the rows, each asked by its check's own reading, on `staging` and on what the filing lays onto
  `develop`: of the feature directories it touches, or, where its diff can trip a check of the whole tree, of the commit in the standing
  scratch tree, a red there stopping the filing with `staging` unmoved or, on `develop`, leaving it to wait. The audit register's row was
  asked before this (494 T50), by the hand-in's own check with its escape, `AUDIT_ENTRY_OK`; T50 gives no reason for honoring the escape
  beyond its being the same check.
- **Reopens**: a batch refused at `develop` for a line that a spec-only filing put there.

## 2026-12-24: a started standalone task holds too (498 T35)

- **Weighed**: `active_task_holds` asked of the standalone tasks' home as of a feature's directory, against
  leaving it unasked, as it was: the hold and the push each passed over a directory with no `tasks.md`, which that home never has.
- **Rejected**: leaving it, since a push could carry a started standalone task's half-done edits; a rule of the home's own, since its
  tasks are worked and handed in as a feature's are.
- **Taken**: `active_task_holds` over the home too, for a delta that touches any standalone task's file, open or closed.
- **Reopens**: unexplained: 498 T35 names none.

## 2026-12-24: the lane's landing is not held by another tree's started task (498 T38)

- **Weighed**: at a landing, the delta of `active_task_holds` read against `main`, since the lane lands `develop`'s own tip and against
  `develop` that delta is empty, or left against `develop`; and against `main` by an edit's changed lines alone.
- **Rejected**: against `main`: of the last 250 pushes it would have refused 8, each for a commit, another task's or a filing's, of a file
  the started task was editing in its own tree; none carried half-done work, and each would have stopped the lane until a builder still at
  work handed in. By lines alone: one of the 8 was held by its lines, as falsely
  (`docs/process/LANDING_TAKES_FINISHED_WORK/measurements/2026-12-24/498-t38-lane-hold/results.md`).
- **Taken**: `active_task_holds` says which commits it reads: those past `develop`. The behavior is as it was, now chosen and tested.
- **Reopens**: a landing found carrying a started task's half-done work, which came onto `develop` by a hand-in or a filing.

## 2026-12-27: no box nested under a finished task's line is read (S2162)

- **Weighed**: a further attempt after 405 T32, S1950 and S2100, not enough because other: the form of task that 405 T32 read a nested box
  for has ended since, and the two that took such readings out missed this one. That reading, of an open box under a started task's
  ticked line, against the task's own line alone, now that each task is a file of its own (`TASK_IS_ITS_OWN_FILE.line_not_read`) and no
  open feature has a `tasks.md` (S1536).
- **Rejected**: keeping the reading: the text the hold reads has a line for each open task's file and none for a finished one's, and
  no `tasks.md` of `develop`, `staging` or `main` held an open box under a ticked task line on 2026-12-27, so nothing could reach it.
- **Taken**: `active_task_holds` through a started task's own open line alone.
- **Reopens**: a task's line that is ticked while its work goes on.

## 2026-12-27: a timed trial's code kept off `staging` (S2236)

- **Weighed**: a further attempt after S1927, not enough because other: S1927 turned the standard change down on the GM's words of 2026-12-26,
  "really heavy" and "we might overfit to that same 4-line change", of one repeated every few hours for good. On 2026-12-27 he gave the word
  for it (Q9, 10:44 PM ET, "yes please actually just start now"), as a few runs started by hand. The overfitting is met outside it: what a
  speed-up gained is judged by `make pace` on the real tasks. So: how the change can be built by real builders as far as `staging` and
  never reach `develop`, which takes what stands on `staging` within seconds: the change handed in and taken back out; promotion held for the length of the runs; a second copy of
  the repository with branches of its own; the hand-in stopped before its swap; or `staging` moved to the closed task alone.
- **Rejected**: handed in and reverted: it reaches `develop` before the revert.
- **Rejected**: promotion held: every other builder's work would wait for the trial.
- **Rejected**: a second copy: its build caches are cold and it shares no load with the others, so its times are not a builder's.
- **Rejected**: a stop before the swap: the swap is not timed, and the task stays open for the runner to start again.
- **Rejected**: `UNFINISHED_CARRY_LANDS_NOTHING` as the rule's decision: it keeps a carry whole, where this leaves the code out by design.
- **Taken**: `trial_code_kept_off`. The builder is timed to a real move of `staging`, and its task ends as any other's.
- **Reopens**: a trial's code found on `staging`, or a task that is no trial handed in with its code set aside.

## 2026-12-28: real small tasks timed, no trial run (S2261)

- **Weighed**: a further attempt after S1927 and S2236, not enough because a question was missing: S1927 judges finished tasks by limits and
  S2236 built a trial of one change, and neither had said which steps hold up a real change of 10 code lines or fewer. The GM, 2026-12-28, on
  five runs of one change: "I didn't realize the overnight plan used the **same** 4-line change.  Is this something where those small tasks
  that we just identified could actually be pulled out and used?"
- **Taken**: the steps read from 15 real tasks. Three were that small: 6.1 minutes at the middle, 4.2 to 9.0, against about 3
  (`measurements/2026-12-28/s2261-small-tasks/results.md`). The slow steps are held by S2391, S2373, S2349 and S2403.
- **Rejected**: `make standard-change RUNS=5`, on the GM's words above. `trial_code_kept_off` stands for a trial that is asked for, unused so far.
- **Rejected**: a task for the model's turns and its reading, a third of the time and more: no needless part that recurs was found.
- **Reopens**: S2391, S2373, S2349 and S2403 closed, and `work-min-to-10` of `make pace` still past its limit of 6.
