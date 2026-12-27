## The input that failed, or the class it belongs to (2026-12-21, RN-229)

- **Weighed**: each fault mended as it was met, or its cause and every site sharing it.
- **Rejected**: the case alone: over 14 conversion trials one refusal was mended eight times, an input at a time, and a comment-only change was
  compiled as code four times.
- **Taken**: `cause_and_sites_named`, `class_mended` and `one_case_says_why`, in the fix builder's rules and the plan template's Rules Check
  (commit 1c4fc83d40). The GM's words are in `specs/500-task-procedures-by-kind-4/request/02-2026-12-21-fix-causes-not-symptoms-the.md`.
  Answers RN-229 with `cause_and_sites_named`. Answers RN-229 with `class_mended`. Answers RN-229 with `one_case_says_why`.
- **Reopens**: a fault met again after a fix that named its cause.

## Asked in one place, or in the plan template too (2026-12-22, 502 T22)

- **Weighed**: the plan template's gate kept beside the fix builder's rule, or cut with the template's other second copies.
- **Taken**: the gate cut and the rule unchanged, since the task named the three gates to keep and every fix builder reads the rule in
  `scripts/container/builder/fix.md`. The list the GM signed off on 2026-12-22
  (`specs/495-task-procedures-by-kind-3/request.md`, "T43 round 4 - SIGNED OFF, with one rename") was written on 2026-12-19, and the gate
  on 2026-12-21, so the list had not weighed it (502 T22's plan section).
- **Reopens**: a fix planned by somebody who does not read that file and mends the case alone.

## Hand fixes asked too (2026-12-24, RN-260)

- **Weighed**: a hand fix, which has no plan section and so met none of the approach checklist's questions, left unasked, or asked by a list of
  its own.
- **Taken**: `cause_and_sites_named`, with how the cause is known, and `class_mended`, as questions 2 and 5 of
  `docs/process/hand-edit-checklist.md` (commit a22e84cfb5). Question 5 lets a site be filed as a task in the same turn; no source gives a
  reason for that exit, or says that it was weighed.
- **Reopens**: a site filed by a hand fix whose fault came back before its task was built.

## A limit raised to fit a slow command (2026-12-24, RN-257)

- **Weighed**: for a check that gave up 103 times in 13 hours at its 10 s and let the work go on: a limit of 60 s, or the reason it took 10.
- **Rejected**: the 60 s: the git merge the check waits for took 0.012 s, so nearly all of the time was the project's own code around it.
- **Rejected**: going on unanswered, which the GM refused too.
- **Taken**: `limit_not_raised`, as a question of the hand-edit checklist (commit a22e84cfb5). His words are in
  `specs/524-lane-builder-followups-15/request.md`, "2026-12-24: a limit is not raised to fit a command that is far too slow (RN-257)".
  Answers RN-235 with `limit_not_raised`. Answers RN-257 with `limit_not_raised`.
- **Reopens**: a limit raised in planned work that hid a fault.

## An ident of its own (2026-12-25, 528 T25)

- **Weighed**: which decision owns the rule: `DEFECTS_FIXED_WHERE_FOUND`, `PLAN_LINTED_BEFORE_REVIEW`, the hand-edit checklist's
  `HAND_EDIT_CHECKLIST_ANSWERED`, or an ident of its own.
- **Rejected**: `DEFECTS_FIXED_WHERE_FOUND`: it says when a defect is mended and by whom, and would stand whatever a fix must reach.
- **Rejected**: `PLAN_LINTED_BEFORE_REVIEW`: its `class_fix_shown` reads a plan's words for how a claimed class was found, and asks no fix
  to take the class.
- **Rejected**: `HAND_EDIT_CHECKLIST_ANSWERED`: planned fixes answer this rule too, and did three days before that list was written.
- **Taken**: this ident, `limit_not_raised` in it: a raised limit is a symptom mended in place of its cause.
- **Reopens**: a rule on how a fix is made that neither this card nor those hold.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-33-33Z/` - of 1,131 plan sections archived since the rule, 357 speak of a cause, 134 of those of its other sites too

## Load lowered so that a bug does not trigger (2026-12-25, 530 T10)

- **Weighed**: whether the rule against lowering a count after a kill, which `MEASURED_MAX_BUILDERS.count_recorded` holds for the builders,
  holds for every load; and which decision owns it then.
- **Rejected**: the builders' decision as the owner: compiler places, documentation places and paused work are outside it.
- **Rejected**: `SETTING_CHANGED_WITHOUT_TASK` as the owner: it says how a setting is moved, and paused work is no setting.
- **Rejected**: a refusal by `make tiers`: no tool can tell load that exposes a bug from load that only slows the work.
- **Taken**: `load_kept_until_mended`, here, since less load is a symptom mended in place of its cause.
  Answers RN-255 with `load_kept_until_mended`. The GM's words are in `F524/request.md`, "2026-12-24: load that exposes a bug is kept on
  until the bug is found (RN-255)".
- **Reopens**: a count lowered after a crash with no urgent work named.

## A raised limit asked about in planned work too (2026-12-25, 530 T10)

- **Weighed**: `limit_not_raised` asked of hand fixes alone, or of planned changes to a check as well.
- **Rejected**: a line in question 8 of the list for a check: that question is whether the limit was measured, and a limit can be measured well
  and still hide a fault.
- **Taken**: question 11 of `docs/process/question-lists/checks.md`.
- **Reopens**: a limit raised in planned work on something other than a check, which hid a fault.

## Asked of every planned task (2026-12-25, S1783)

- **Weighed**: question 11 of the list for checks alone, or every planned task asked whether it hides a fault. S1780 had been filed as a lane
  task to hold real findings back for 30 minutes, and no question of the lane's list was against it.
- **Taken**: question 3 of `docs/process/question-lists/aim.md`, for `limit_not_raised` and `load_kept_until_mended`; the plan review blocks
  an aim that hides a fault. What was turned down is in `QUESTIONS_ANSWERED_IN_PROPORTION`'s history.
- **Reopens**: a task the GM says hides a fault though that question was answered.

## A fix shown to hold under the load, not at rest (2026-12-27, 530 T20)

- **Weighed**: a further attempt after 530 T10, 527 T16, not enough because the rule was too loose: both kept the load on and did not say what
  shows that the mend holds. The case is in RN-255: a watchdog's fix, called done at 19 MB, did not hold.
- **Taken**: `load_kept_until_mended` asks for a reading taken under the load that brought the fault out, and question 3 of
  `docs/process/question-lists/aim.md` asks it of every planned task.
- **Rejected**: question 9 of the list for a check alone: it is asked of tests, and the watchdog is none.
- **Reopens**: a fix of a fault that load brought out, called done on a reading at rest, that did not hold.

## What becomes of load with no bug behind it is told elsewhere (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T10, not enough because a question was missing: it wrote, on two cards the same day, that load which only slows the
  work is lowered at once.
- **Taken**: `load_kept_until_mended` says whose rule such load is, and no longer what it asks. No behavior changes.
- **Rejected**: the words kept here and taken out of `SETTING_CHANGED_WITHOUT_TASK.limit_raised_quickly`: whoever lowers a limit reads that card.
- **Reopens**: load that only slowed the work kept on by someone who read this card alone.
