## Every finding fixed in place, or the edge case carried (2026-12-05, 468 T165)

- **Weighed**: every finding of a batch's review fixed before the batch lands, against carrying some as tasks. In the week before, 93
  were fixed in place, 56 of them edge cases; a fix-up took a median of 14 minutes, and 21 of 47 checked drew new findings.
- **Taken**: `edge_carried`, `others_in_place` and `refused_filing_red`, as a trial judged on changes that reach `main` per hour, 1.43
  before it. The GM's question raised it and he approved the proposal: `specs/503-top-level-tidy/rulings-2026-12-05/part-1.md`,
  RN-073 and RN-074. Answers RN-048 with `edge_carried`. Answers RN-073 with `edge_carried`. Answers RN-073 with `others_in_place`.
  Answers RN-074 with `edge_carried`. Answers RN-157 with `others_in_place`. Answers RN-174 with `others_in_place`.
- **Rejected**: `prose` carried with it: the guard read past its bar before the start (`prose_held_back`; the tier review's finding
  f239).
- **Reopens**: landings per hour no better than 1.43, or a carried finding that a later change was built on.

## A trial in the decisions' log, or a decision (2026-12-22, 503 T42)

- **Weighed**: the trial left in `docs/process/process-decisions/part-10.md`, against a decision its code cites.
- **Taken**: a decision (503 request.md, 2026-12-22). The trial's figures of after its start are still owed, and the code goes on as it
  was built.
- **Reopens**: those figures.
- **Measurements**: what became of each class since the trial's start
  - `2026-12-22T22-18-38Z`: of 125 edge findings to 2026-12-09, 121 were deferred to a task; of 40 on prose, none

## A closed feature's finding: a named follow-ups feature, or a standalone task (2026-12-26, S1254)

- **Weighed**: a further attempt after 477 T02, not enough because it named features by number, and those close in their turn. The choice
  was a list in the code of each closed feature and the one that takes its findings, against asking the specs at each filing whether the
  feature takes a task.
- **Taken**: `closed_to_standalone`, asked at each filing.
- **Rejected**: the list. It sent the findings of 468 and 470 to 477, which has closed since, and those of no one feature to 464, closed
  too, so each of these filings would have been refused.
- **Rejected**: an open successor the closed feature's spec names. It closes in its turn, and a finding on one corner of landed work
  rarely serves the successor's goal.
- **Weighed**: a limit this passes: 477's spec ("Out of scope") kept 477 T02 from routing any other closed feature's findings to a fallback without
  the GM's approval. That was written before there were standalone tasks and before a closed feature refused every filing; the GM has since
  taken standalone tasks for work of no feature (498's request). He was not asked about these findings themselves.
- **Reopens**: the GM ruling otherwise; or carried findings left undone among the standalone tasks more often than those a feature holds.
