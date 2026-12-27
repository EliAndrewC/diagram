## Merged by its writer, at the fix (2026-12-19, 497 T42, 497 T48)

- **Weighed**: main merged into `staging` after the landing, as before; the batch merged into `staging` as soon as its fix is written; the
  fix put on `staging` first and copied to the batch; or one long-lived branch in place of two. The figures here
  are from `docs/process/FIXUP_MERGED_BY_ITS_BUILDER/measurements/2026-12-19/497-t42-validation-repair-return/results.md`.
- **Rejected**: after the landing alone: of 429 takings of main 60 stopped, 48 of them with a fix-up in main, and `staging` lacked main
  1,021 minutes over those 48. A fresh builder then had to learn both sides.
- **Rejected**: the fix on `staging` first: replayed on the 48, 28 stop as the fix is put there and 7 more stop later.
- **Rejected**: one branch: 36% of batches needed a fix after the full gate, and those reds would stand on the branch every builder starts
  from.
- **Taken**: `merged_at_hand_in`, `batch_never_waits`, `conflict_is_the_builders` and `main_taken_as_backstop`. The GM approved it
  (497 request.md, 497#1). Replayed on the 48: 10 leave no conflict, 31 are resolved during the second check, 7 stop again, and `staging`
  would lack main 279 minutes. Answers RN-083 with `merged_at_hand_in`. Answers RN-083 with `main_taken_as_backstop`.
  Answers RN-219 with `merged_at_hand_in`. Answers RN-219 with `main_taken_as_backstop`.
- **Reopens**: stopped takings of main, each taken as a task of its own, past 1% of the last 500 landed tasks (a GUESS, and a bound from
  above, since a taking names no task). 497 T48 also set one judgment for two weeks on: the share of takings that stop, 21.9% from
  2026-12-13, or the median minutes `staging` lacks main after a stop, 18.4, no lower than before.

## An ident of its own (2026-12-25, 528 T38)

- **Weighed**: which decision owns the fix-up's merge, which cited none: `EJECTED_COMMITS_ONE_REPAIR`, `RED_CHANGE_TAKEN_OFF_STAGING`,
  `UNFINISHED_CARRY_LANDS_NOTHING`, `BUILDER_STOPS_READY_TO_LAND`, or an ident of its own.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it covers changes promotion throws out, and a fix-up's batch throws nothing out.
- **Rejected**: `RED_CHANGE_TAKEN_OFF_STAGING`: it says how a red change leaves a branch; how a mend reaches one can change with that
  unmoved.
- **Rejected**: `UNFINISHED_CARRY_LANDS_NOTHING`: it holds a commit to being brought over whole, whoever brings it and when.
- **Rejected**: `BUILDER_STOPS_READY_TO_LAND`: it says when a builder may end, not what a fix-up owes `staging`.
- **Taken**: this ident; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-10-59Z/` - from 2026-12-20 to 2026-12-24: 9 fix-ups merged by their builders, 4 with a conflict they resolved. Main
    was taken 3 times, each stopped, all on 2026-12-20 before the first of those merges.
- **Reopens**: a rule of how a fix-up reaches `staging` found in the code that this card does not hold.

## A mend made twice (2026-12-15, 477 T599)

- **Weighed**: two fix-ups of one red left for the merge of main to settle, or the second started from the first; and which fix-ups it
  takes, those carried to `staging` since its batch was cut, as the task's line said, or any its batch lacks.
- **Rejected**: the merge alone, though it now takes the fuller side where one side's added lines hold the other's: the two mends that met
  had the same lines under different comments and names (the task's plan section, from commits 50d88131fa and 3f5af6b4d7), stopped main on
  five files, and every new builder tree was refused until they were mended.
- **Rejected**: only those since the cut: an older one that the batch lacks collides the same way.
- **Taken**: `standing_fixup_taken_first`, for any fix-up the batch lacks.
- **Reopens**: main stopped again on one red mended twice.

## Which decision owns it (2026-12-25, 528 T57)

- **Weighed**: this one, `EJECTED_COMMITS_ONE_REPAIR` and `CHECKS_RERUN_ONLY_WHAT_CHANGED`.
- **Taken**: this one, weighed together with it: were fix-ups put on `staging` in another way, what a later one must take first would
  change. No behavior changed.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it covers changes thrown out, and a fix-up's batch throws none out.
- **Rejected**: `CHECKS_RERUN_ONLY_WHAT_CHANGED`: it says which checks a fix-up's own attempt runs, not what the fix-up holds.
- **Reopens**: what a later fix-up takes first no longer depending on how fix-ups reach `staging`.

## A fix-up its builder merged is named too (2026-12-26, S1695)

- **Weighed**: a further attempt after 477 T599, not enough because a plain bug: 497 T48 gave a fix-up a second way onto `staging`, its
  builder's merge, and the brief went on reading the lane's carry alone. How the brief finds a merged one: by the merge's subject, as a
  carried one is found, or by a record kept beside `staging`; and which commit the later builder takes.
- **Rejected**: a record kept beside it: the subject travels with the history, and the merges made before this change have it already.
- **Rejected**: the merge as what is taken, since it holds the whole batch; and the merge's subject alone as the sign that a batch holds
  the fix: main held the fixes of r679 and r681 that day, and neither merge.
- **Taken**: `standing_fixup_taken_first`, whose words did not change: the fix is the merge's second parent.
- **Measurements**: read from git on 2026-12-26, a batch cut from `origin/main` (9a7fb23c19) would lack two such fix-ups, r686 and r692, and
  its brief would name neither.
- **Reopens**: main stopped again on one red mended twice, the earlier mend on `staging` under a subject this does not read.
