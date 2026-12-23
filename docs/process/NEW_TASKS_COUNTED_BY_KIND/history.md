## What counts as a regression (2026-12-02, 471 T18)

- **Weighed**: a rule that reads the titles, a tag set at filing, or the tag with a cross-check.
- **Taken**: `regression_tagged`, `undertagging_shown` and `nothing_dropped`. The GM had asked for the ratio and warned that a metric
  can mislead and be gamed: `specs/503-top-level-tidy/rulings-2026-12-02.md`, RN-067.
- **Rejected**: the titles alone: 471 T15 found no rule that separates a regression from an old defect.
- **Rejected**: the tag alone: leaving it off lowers the rate.
- **Reopens**: the untagged tasks naming a commit running above the tagged ones for a week, or the unclassified past a fifth of those
  filed.

## One ratio, or the kinds apart (2026-12-05)

- **Weighed**: tasks opened against tasks closed as one ratio, against the kinds counted apart.
- **Taken**: `kinds_apart`, the kinds left for the process review to set. The GM's words are in
  `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`, RN-075.
- **Reopens**: a mark at filing for an old defect found nearby or a planned task.

## Three entries of a log, or a decision (2026-12-22, 503 T42)

- **Weighed**: the entries left in `docs/process/process-decisions/part-5.md`, against a decision the count cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: the process review's own metrics.
- **Measurements**: the marks the task lines carry
  - `2026-12-22T22-18-38Z`: of 9,998 task lines, 717 carry a bug fix's tag and 2 a regression's
