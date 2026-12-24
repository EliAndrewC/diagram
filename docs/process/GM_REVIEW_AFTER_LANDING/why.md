Work used to wait on the GM: features stayed open for a long time over questions sent up to him. So a feature lands with his review
still open, and he reads the rows when he chooses. That only works while the queue is worth reading. When it held every ruling of the
round arbiter, 443 of its 465 open rows were not his to decide (an audit of 2026-10-26), and he had begun to ignore it. So the queue
takes few kinds of row, and a question passes an independent check before it is his.

`rows_by_tool`: an accepted finding and a known drift are rows he may read and overturn, not decisions, so neither passes
`escalation-check`. One writer adds the row and the box together, so no row waits without its box. Two other tools touch the files: a
task's move copies its rows to the feature it moves to, and `make tick` ticks the box where no row waits. An acceptance's reason is
two words or more, because the GM reads it; no source explains the number. A shorter one is refused, with no escape: write the
reason. A hand edit of the file is not refused by this decision's code.

`rulings_stay_logged`: a ruling binds the session and is no question, so a row for each buried the few that were. It covers every
ruling, whatever fired it, and every fix built.

`for_gm_asked`: a question written into a ruling's prose reached nobody, since no list reads prose. The refusal looks for fixed
phrases, in any case: "the GM's to decide", "the GM's call", "the GM's question", "the GM's decision", "for the GM to", "held for the
GM", "the GM must decide", "the GM should decide" and "GM's choice". They were drawn from the audit's rows that handed him something.
Other wording passes. It has no escape: move the question to `for_gm`, or reword a sentence that asks him nothing. A declined fix is a question because
not building what the arbiter ordered wants his decision.

`question_judged`: the check stands between the session and the GM because the session that raises a question is the one that thinks it
matters. A question is four words or more, a sentence he can answer; a verdict's reason is two words or more. No source explains
either number. A shorter one is refused, and so is a verdict on a row already judged or on a row that is no question. None has an escape.

`kept_superseded`: a kept question is the GM's to answer, so the session may not withdraw it. The one exception is a question whose
premise the record has since overturned: it would stay listed as his decision with nothing left to decide. The later question must
be in the same feature's queue, after the first.

`owed_question_holds`: a landed question nobody judged would sit in the queue unseen by the GM. The check reads the features whose
`gm-review.jsonl` the change carries, against the base that change is judged on, so one task's hand-in is not refused for another's
question. A question since judged on `develop` or `staging` is settled: a lane batch is frozen when formed, and the verdict, recorded
later, could never enter it, so the batch would be refused at every restart. A filing holds back only the feature with a question
the filing adds, because the same row would refuse the promotion that carries it. A line of the file that does not parse is
passed over, so one broken line does not hide the rest. To pass, dispatch `escalation-check`, then run `make gm-escalated`.

`kept_named`: a kept question is told to the GM in the turn it is kept, or he would have to go and look for it. The Stop refuses once a
message, so a turn can always end. It counts as named where the id stands in the final message or in anything said since his last
one. An older kept question is not asked for again; `make gm-review` holds it. It has no escape beyond the second attempt.

`box_follows_rows`: the box is what shows a landed feature still has something for him. One box stands for all the rows, and a
feature with no row for him has none. A row added after he reviewed the rest opens the box again, so that it does not sit
behind a ticked one. The box holds no landing, since waiting for him is what this decision ends. A fault of the code: a ticked box
written without its `[lands-open]` mark is not opened again.

`pending_state`: it tells a feature whose work is done from one in progress. It asks for an unreviewed row, because a box with no row
behind it has nothing for him; whether that feature is closed is `docs/process/FEATURE_CLOSES_WITH_REPORT/`'s.

`decisions_listed_first`: his decisions come from the kept questions alone. When they were read from a hand-edited file, a field under
another name dropped one ruled his. A row of the research ranking held behind other work is listed apart, since it waits on that work
and not on him. `F=` lists one feature's rows, and `EXPLAIN=1` gives each row in full.

`review_recorded`: his agreement in conversation that a row needs no more action is his review, so a session may record it with his
words, two or more (no source explains the number). `ROW=` is for one row settled while the others wait. Ticking the box can close the
feature, so there the closing check of `docs/process/FEATURE_CLOSES_WITH_REPORT/` is asked first, and a refusal marks no row.

`overturn_moves_row`: the feature has landed, so what he overturns is new work, and an open feature is where work is done. The one row is
marked reviewed; the others still wait, since he has not spoken of them. A fault of the code: it takes a closed feature as `TO=`, or
the row's own. Name an open one.
