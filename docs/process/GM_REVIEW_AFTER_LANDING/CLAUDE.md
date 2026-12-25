Work lands before the GM reviews it, and what waits for him reaches one queue through one door

- `rows_by_tool`: a row of a feature's `gm-review.jsonl` is a finding accepted with a reason (`make accept F= FINDING= REASON=`), a
  known drift (`make claims-known`) or a question, written by those tools, never by hand.
- `rulings_stay_logged`: every other ruling and fix of the round arbiter stays in `arbiter.jsonl`.
- `for_gm_asked`: a ruling asks the GM in its `for_gm` field. One whose `why` or `what` hands him a decision without it is refused;
  put the question in `for_gm`. A fix the session declines becomes a question by itself.
- `question_judged`: a question (`make gm-question F= Q= SOURCE=`, `for_gm`, a declined fix) is written owed `escalation-check`.
  `make gm-escalated F= ROW= VERDICT=KEEP|CUT REASON=` records the verdict: KEEP makes it the GM's decision, CUT closes it.
- `kept_superseded`: a kept question he has not reviewed is cut only with `SUPERSEDED_BY=<a later question row of the feature>`.
- `owed_question_holds`: a push or a hand-in that carries an owed question is refused; a filing leaves that feature's directory behind
  (`LANDING_TAKES_FINISHED_WORK.filing_holds_back`). Judge the question; one the GM has already answered himself is recorded with `make
  gm-reviewed` instead. No other escape.
- `kept_named`: a final message that does not name a question kept since the GM's last message is refused once. Name its id,
  `<feature>#<row>`, with the question.
- `ready_task_named`: a task held for the GM becomes his when the tasks it waits on have landed and his open question is all that holds
  it. A final message that does not name it is refused once a task. Name its id, `<feature> T<n>`, and that it is his now. No escape.
- `box_follows_rows`: an unreviewed row gives its feature one `GM review` box, opened again if ticked. It holds no landing, and
  the feature's last `make tick` ticks it where no row waits.
- `pending_state`: with that box the one open and a row unreviewed, `make open-features` reads `done - GM review pending`.
- `decisions_listed_first`: `make gm-review` lists his kept questions, then the owed ones, then the rows he may read.
- `review_recorded`: `make gm-reviewed F=` marks the rows reviewed and ticks the box; `ROW=` marks one row alone; `WORDS=` keeps his words.
  With `OVERTURN=` they are dropped: give `ROW=<row> WORDS=` first, then the overturn.
- `overturn_moves_row`: `make gm-reviewed F= OVERTURN=<row> TO=<feature>` turns a row into an open row of another, open feature.
