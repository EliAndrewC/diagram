## The landing's records taken off main (2026-12-14, 486 D7, 486 T09, 486 T10)

- **Weighed**: the landing going on committing its records onto main; every record written by the hand-in; or a split between the
  hand-in and a filing onto `staging`. The GM's words of 2026-12-13 (`specs/486-one-writer-one-home/request.md`) put all state through
  `staging`.
- **Weighed**: `make land-tooling`, left as it was: its rows already land in its one commit, as a hand-in's do (486 D7, 486 T09).
- **Rejected**: the landing's own commits: they were a second writer of the same records, met again as conflicts.
- **Rejected**: every record written by the hand-in: what the gate regenerates under `pool/` is made at the landing, and no check compares
  it before the next gate writes it again, so it is filed (486 D7).
- **Rejected**: `refs.json` regenerated at landing, the GM's answer of 2026-12-12 to 483 T09: his later words reach all state. What
  he had kept then, only the idents a change touches, stands.
- **Taken**: `push_adds_nothing`, `compared_file_by_hand_in`, and `rest_filed_to_staging` for `pool/` and the owed ledger rows.
- **Reopens**: a generated file that a check compares found stale on main after a landing.

## The carries and known drifts too (2026-12-14, 486 T25)

- **Weighed**: the last two commits a landing still made, left as they were or filed as `pool/` is.
- **Rejected**: left as they were: 486 FR-008 allows a landing no tracked file.
- **Taken**: `rest_filed_to_staging` for both, and `filed_claims_row_answers`, each for its reason in `why.md`.
- **Reopens**: a landing refused on a carry or a drift that stands on `staging`.

## A part held back is a stop (2026-12-14, 486 T26)

- **Weighed**: a filing that holds a feature's directory back said as filed, or as a stop naming it.
- **Rejected**: said as filed: `staging` had taken nothing of that directory, and its rows went with the scratch tree.
- **Taken**: the second half of `landing_tree_put_back`.
- **Reopens**: a record said as filed that `staging` lacks.

## An ident of its own (2026-12-25, 528 T31)

- **Weighed**: which decision owns where a landing's records go: `TASK_TICK_BRANCH`, `CHECK_PASS_OWES_LEDGER_ROW`,
  `RESEARCH_CLAIMS_CHECKED`, `LANDING_TAKES_FINISHED_WORK`, or an ident of its own; and `STATE_WRITTEN_BY_ITS_HAND_IN`, the survey's other
  name for it.
- **Rejected**: `TASK_TICK_BRANCH`: it says when a task is done, and its `landing_ticks_nothing` is this rule for the tick alone.
- **Rejected**: `CHECK_PASS_OWES_LEDGER_ROW`: it says which pass owes a row, and would stand if the landing wrote them.
- **Rejected**: `RESEARCH_CLAIMS_CHECKED`: it says that a carry and a drift are recorded, not on which branch.
- **Rejected**: `LANDING_TAKES_FINISHED_WORK`: it says which work a landing takes in, not what the landing may write.
- **Rejected**: `STATE_WRITTEN_BY_ITS_HAND_IN`: a part of the records is filed, by no hand-in.
- **Taken**: this ident; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-09-16Z/` - commits on main made by a landing itself, by month: 352 in October
    2026, 1,408 in November and 337 in December up to the rule; none of the 4,318 commits after it, to 2026-12-21.
- **Reopens**: a tracked file that a landing writes found in the code that this card does not name.

## A rekey that failed is said (2026-12-26, S1520)

- **Weighed**: `compared_file_by_hand_in`, served: a hand-in whose `claims rekey` failed passed its reply over, as it had since 486 T10. The
  rekey refused every run from c719257a49 to repair r719, and nobody was told (S166).
- **Rejected**: the hand-in refused: the fault may be another change's, and the claims gate refuses a row left behind.
- **Taken**: the hand-in says the failure, with its exit and its reply, and goes on.
- **Reopens**: a claims row found at a place its unit has left, with no hand-in having said a failed rekey.
