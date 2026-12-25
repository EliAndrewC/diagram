Findings, questions and offers reach the GM only after an independent check has filtered them

- `review_filtered`: a `settlement-review`, `building-review` or `size-audit` the session dispatches owes the filter, an
  `escalation-check` dispatched on the draft. Once the review is back, the turn's end is refused, once a review, until the filter
  is dispatched. Relaying nothing: dispatch the review with `ESCALATION_OK="<why>"` in its prompt.
- `disposed_review_passes`: a returned review whose own ledger rows dispose of every finding owes no filter. A row from
  2026-10-11 on says how each was disposed: fixed, verified, accepted with a reason, filed, or nothing found (the row
  names no finding, or its verdict is clean). One left for the GM still owes the filter.
- `question_filtered`: a final message that puts a question or a decision to the GM, no filter dispatched since his last message,
  is refused, once a message. Dispatch `escalation-check` on it and send what it keeps; no escape.
- `offer_significant`: an offer to change a decision already made is no question. A final message carrying only offers, no filter
  dispatched since his last message, is refused, once a message, with the significance test: the filter keeps an offer only where
  the decision might otherwise have been put to him as a question. No escape.
- `required_fix_cut`: the filter cuts an item whose only choice is whether to carry out a fix the work cannot move on without;
  the session carries it out. No escape.
- `answered_question_cut`: the filter cuts a question that our documentation or history already answers; the session does as they
  say. Where it has a specific reason not to, the departure and its reason are the item, judged as any other. No escape.
- `one_off_owed`: a turn that puts a one-off off (`I'll amend X once it lands`) is held until `make owe NOTE= WHEN=` has it on the owed
  list. It passes where something of the session's carries the work: a background job or agent, a hand session it started, a task
  filed that turn. Already done: `make stop-pass RULE=owed WHY=`, for the lines the hold named alone. An item past its date
  holds a Stop, at most once an hour (GUESS), until `make owed-done ID=`; no escape. One that cannot be done yet is left open: the
  next Stop passes, and it is named again an hour on. A filing is no such one-off: it is run now
  (`COORDINATOR_KEPT_AWAKE.wait_for_conditions`).
- `standing_change_ruled`: a promised change in how the session works (`from now on I ...`) is held until `escalation-check`
  (`MODE: PROMISE`) has ruled it and `make promise-ruled` recorded that, one recorded ruling ending the hold for every
  promise then open; ruled NOT ENFORCED, the message says it is an intention and no guarantee. No such change in
  the line: `PROMISE_OK: <why>`.
- `lapse_mended`: a final message that answers the GM, admits a lapse of the session's own and says nothing that mends it is held, once a
  message, some seconds after the turn's end: the session is woken with the sentence. A small model reads for it. Tell him the fix in hand,
  the task that holds it, or why nothing is owed; where the reader is wrong, go on and say nothing of it. No escape, since it holds
  nothing back.
