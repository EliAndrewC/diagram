Findings, questions and offers reach the GM only after an independent check has filtered them

- `review_filtered`: a `settlement-review`, `building-review` or `size-audit` the session dispatches owes the filter, an
  `escalation-check` dispatched on the draft. Once the review is back, the turn's end is refused, once a review, until the filter
  is dispatched. Relaying nothing: dispatch the review with `ESCALATION_OK="<why>"` in its prompt.
- `disposed_review_passes`: a returned review whose own ledger rows dispose of every finding owes no filter. A row from
  2026-10-11 on says how each was disposed: fixed, verified, accepted with a reason or filed, or that it is left for the GM.
- `question_filtered`: a final message that puts a question or a decision to the GM, no filter dispatched since his last message,
  is refused, once a message. Send what the filter keeps. A line naming a kept question's id (`<feature>#<row>`) passes; no escape.
- `offer_significant`: an offer to change a decision already made is no question, but owes the same filter, which keeps it only
  where the decision might otherwise have been put to him as a question.
- `required_fix_cut`: the filter cuts an item whose only choice is whether to carry out a fix the work cannot move on without;
  the session carries it out. No escape.
- `one_off_owed`: a turn that puts a one-off off (`I'll file X once it lands`) is held until `make owe NOTE= WHEN=` has it on the
  owed list. An item past its date holds a Stop, at most once an hour (GUESS), until `make owed-done ID=`. Already done, or the
  next step in hand: a final-message line `OWED_OK: <why>`.
- `standing_change_ruled`: a promised change in how the session works (`from now on I ...`) is held until `escalation-check`
  (`MODE: PROMISE`) has ruled it and `make promise-ruled` recorded that; ruled NOT ENFORCED, the message says it is an
  intention and no guarantee. No such change in the line: `PROMISE_OK: <why>`.
