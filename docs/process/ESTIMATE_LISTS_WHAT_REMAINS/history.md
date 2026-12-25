## An hour range is held until the pieces are listed (2026-12-05, 470 T123)

- **Weighed**: a session's promise to name the unfiled steps in its estimates, after a week of the same range; the independent check ruled
  that a guard must hold it. Then what counts as an estimate, and which list answers it.
- **Rejected**: any list in the message as the answer: the task asked for one of the remaining pieces, naming the plan steps no task box
  covers.
- **Rejected**: ranges of days or weeks, which the task did not name.
- **Taken**: `hour_range_held` with its escape, `remaining_pieces_listed` and `time_left_only`.
- **Reopens**: an estimate that passed with its list and still left out a step of the plan; or wrong holds, on a range that was not of
  work left, in the span of more than 4% of the last 50 landed tasks (a GUESS; a bound, each hold taken as a task of its own).

## A lead-in must name what remains (2026-12-05, 470 T125)

- **Weighed**: `pieces` and `steps` alone as a lead-in, which passed `Steps landed today:` over a list of finished work.
- **Rejected**: keeping them: the two words name no work left.
- **Taken**: `remaining_pieces_listed` without them; `remaining pieces` and `steps left` still answer.
- **Reopens**: what reopens the entry above.

## A decision of its own (2026-12-25, 528 T69)

- **Weighed**: the ident that owns these rules, which cited a GUESS: `GM_ESCALATIONS_FILTERED`, `CRUCIAL_DEFECT_NOT_DEFERRED`,
  `FEATURE_CLOSES_WITH_REPORT`, or a new one.
- **Rejected**: `GM_ESCALATIONS_FILTERED`, which the code once cited: it settles whether a thing reaches the GM, not whether a figure
  he is given is whole.
- **Rejected**: `CRUCIAL_DEFECT_NOT_DEFERRED`, held at the same moment for another reason: either could go and the other stand.
- **Rejected**: `FEATURE_CLOSES_WITH_REPORT`: it asks for what is owed when a feature closes, and an estimate is given long before.
- **Taken**: this ident. No rule's behavior changed.
- **Reopens**: estimates worked out by a tool from the plan's steps, which would leave none out.
- **Measurements**:
  - `measurements/results/2026-12-25T08-19-30Z/`: 5 holds in 20 days and 2 escapes. One hold was on hours already lost, its escape saying so.
