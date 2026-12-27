## A checklist for hand fixes (2026-12-24, RN-260)

- **Weighed**: hand fixes held to the approach checklist, or to a list of their own.
- **Taken**: `answered_before_edit`, on nine questions written that day (commit a22e84cfb5). The GM's ruling is in
  `specs/526-lane-builder-followups-16/request.md`, "2026-12-24: hand edits have a checklist of their own (RN-260)". `small_or_not_by_hand`,
  `branch_users_paused_first` and `seen_working_live` are the session's own questions, not his. Two incidents stand behind them. On
  2026-12-24 `develop` was moved by hand while check-3877 was in test, and the green batch was lost (the lane's log, 17:56:23Z and
  17:56:25Z). The 131 asks a check gave up on in 13 hours are the checklist's own words (its question 9), and no other record gives that
  figure: RN-257 counts 103 in 13 hours for the same check (looked for 2026-12-25). Answers RN-260 with `answered_before_edit`.
- **Rejected**: the approach checklist: it is answered in a plan section, which a hand fix has none of.
- **Reopens**: a fault of a hand fix that none of the nine questions would have caught.

## A gain over the old time, or the time the work should take (2026-12-24, RN-258)

- **Weighed**: a speed fix judged by its ratio to the old time, or against what the work should take.
- **Rejected**: the ratio: the session had set 2 s as the aim for a check whose git command takes 0.012 s.
- **Taken**: `judged_by_what_it_should_take`. The GM's words are in `specs/524-lane-builder-followups-15/request.md`, "2026-12-24: a
  speed-up is judged against what the work should take"; the ten times is his "order of magnitude". He left the wider cure to the process
  reviewer's notes for now. Answers RN-258 with `judged_by_what_it_should_take`.
- **Reopens**: the process review taking up RN-258 for planned speed work.

## An exception noted in the code, or told to the GM (2026-12-24, RN-259)

- **Weighed**: an exception kept with its reason in a comment, or put to the GM.
- **Rejected**: the comment: the coordinating session's tree had built its own tools 46 times in 36 hours for a reason that stood only there.
- **Taken**: `kept_exception_told_to_gm`. The GM's words are in `specs/526-lane-builder-followups-16/request.md`, "2026-12-24: a rule agreed on
  is carried through everywhere, and an exception to it goes to the GM (RN-259)". Answers RN-259 with `kept_exception_told_to_gm`.
- **Reopens**: the process review taking up RN-259 for work of every kind.

## An ident of its own (2026-12-25, 528 T25)

- **Weighed**: which decision owns the checklist: `TASK_APPROACH_ANSWERED`, `EXPEDITE_BYPASSES_FULL_GATE`, `GM_ESCALATIONS_FILTERED` for
  the exceptions, `TIME_THE_GOAL_COUNT_THE_GATE` for the speed question, or an ident of its own.
- **Rejected**: `TASK_APPROACH_ANSWERED`: its answers stand in a plan section and are held at the tick, and a hand fix has neither.
- **Rejected**: `EXPEDITE_BYPASSES_FULL_GATE`: it says which checks an urgent fix may skip, and would stand unchanged with no checklist.
- **Rejected**: `GM_ESCALATIONS_FILTERED`: it keeps needless questions from the GM, where this rule makes sure one kind reaches him.
- **Rejected**: `TIME_THE_GOAL_COUNT_THE_GATE`: it chooses between time and count as the measure, not how near the floor is near enough.
- **Taken**: this ident. The questions on cause and on hiding a fault went to `FAULT_FIXED_AT_ITS_CAUSE`, which planned fixes answer too.
- **Reopens**: the two checklists made one.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-33-33Z/` - 31 files of answers in the session's folder, no two the same: 29 with all nine
    lines as the filing scripts count them, 2 with one answer under 15 characters

## The rule on what work should take, here or in one place (2026-12-25, S1546)

- **Weighed**: whether the hand fixes keep their own wording, now that planned speed work is asked the same.
- **Taken**: `judged_by_what_it_should_take` points to `TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out`.
- **Rejected**: the rule written out in both: the list for speed work, written a day after this checklist, had already left it out.
- **Reopens**: a hand fix that the wider rule does not fit.

## The refusal, in one session's scripts or at the filing (2026-12-26, S1479)

- **Weighed**: a further attempt after RN-260, 529 T03, 529 T07, not enough because nothing enforced the rule: the scripts were three copies of
  one test in one session's folder, `make hand-fix` was asked by nobody, and the day's list tells of a fix once it has landed.
- **Taken**: `answered_before_edit` is held by `make file-staged`, on the answers that `make hand-fix` keeps. All ten questions are asked
  there, where the scripts counted nine lines.
- **Rejected**: a target of its own for hand fixes: `make file-staged` run by hand would still have filed one unasked.
- **Rejected**: an escape: a commit that is no fix is answered in ten lines, and a tool's is told by its subject.
- **Rejected**: a paperwork tree left out whole: the record of a close-out or a spec-cycle covers its pages, and no code (the plan review of
  S1479).
- **Reopens**: a tool's commit stopped for answers, or a hand fix found on `develop` with none.

## Size decides, not what a fix affects (2026-12-27, 530 T13)

- **Weighed**: `small_or_not_by_hand` silent on a small fix with a wide effect, or saying that it goes by hand all the same.
- **Taken**: said there and in question 7 of the checklist. Answers RN-248 with `small_or_not_by_hand`. The GM's words are in `F516/request.md`,
  "2026-12-23: small, easy fixes are expedited, by size and never by what they affect; whether that becomes a documented procedure (RN-248)".
- **Rejected**: a number of lines for small: he gave none, and the fixes of that day have not been measured.
- **Reopens**: the times and later faults of the fixes made by hand on 2026-12-23, once they are read.
