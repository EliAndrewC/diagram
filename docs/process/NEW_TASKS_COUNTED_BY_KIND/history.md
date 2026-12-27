## What counts as a regression (2026-12-02, 471 T18)

- **Weighed**: a rule that reads the titles, a tag set at filing, or the tag with a cross-check.
- **Taken**: `regression_tagged`, `undertagging_shown` and `nothing_dropped`. The GM had asked for the ratio and warned that a metric
  can mislead and be gamed: `specs/503-top-level-tidy/rulings-2026-12-02.md`, RN-067. Answers RN-067 with `regression_tagged`.
- **Rejected**: the titles alone: 471 T15 found no rule that separates a regression from an old defect.
- **Rejected**: the tag alone: leaving it off lowers the rate.
- **Reopens**: the untagged tasks naming a commit running above the tagged ones for a week, or the unclassified past a fifth of those
  filed.

## One ratio, or the kinds apart (2026-12-05)

- **Weighed**: tasks opened against tasks closed as one ratio, against the kinds counted apart.
- **Taken**: `kinds_apart`, the kinds left for the process review to set. The GM's words are in
  `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, RN-075. Answers RN-067 with `kinds_apart`. Answers RN-075 with `kinds_apart`.
- **Reopens**: a mark at filing for an old defect found nearby or a planned task.

## Three entries of a log, or a decision (2026-12-22, 503 T42)

- **Weighed**: the entries left in `docs/process/process-decisions/part-5.md`, against a decision the count cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the process review's own metrics.
- **Measurements**: the marks the task lines carry
  - `2026-12-22T22-18-38Z`: of 9,998 task lines, 717 carry a bug fix's tag and 2 a regression's

## Which commit brought a bug, looked up afterwards (2026-12-26, 529 T14)

- **Weighed**: the filer or the mender naming the commit, against a command that finds it later with `git blame` and a small model's read.
- **Taken**: `origins_backfilled`. The GM wants no lasting cost at a filing or a mend, and the record outside source control:
  `specs/open/features/529-process-changes-learn/request/01-2026-12-26-the-day-s-work-and-the-bug-index.md`.
- **Rejected**: more weight on `regression_tagged`: a filer seldom knows the commit, and 2 of 9,998 task lines carried the tag on 2026-12-22.
- **Rejected**: the tasks filed as a bug's mend alone: the tag is often left off, and some mends belong to no task.
- **Reopens**: the GM settling who reads the record, or a sample read by hand where fewer than half the named commits hold.
