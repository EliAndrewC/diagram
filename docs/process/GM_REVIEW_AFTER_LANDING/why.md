A feature lands with the GM's review still open so that work does not wait on him, and he reads the rows when he chooses. He reads the
queue only while it is worth reading, so it takes few kinds of row, and a question passes an independent check before it is his.

`rows_by_tool`: an accepted finding and a known drift are rows he may read and overturn, not decisions, so neither passes
`escalation-check`. One writer adds the row and the box together, so no row waits without its box. Two other tools touch the files: a
task's move copies its rows to the feature it moves to, with the box, and `make tick` ticks the box where no row waits. An acceptance's reason is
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
The two-word test does not bind a cut with `SUPERSEDED_BY=`, where a one-word reason passes; no reason is recorded.

`kept_superseded`: a kept question is the GM's to answer, so the session may not withdraw it. The one exception is a question whose premise
the record has since overturned: it would stay listed as his decision with nothing left to decide. The later question must be in the same
feature's queue, after the first; no source explains either limit.

`owed_question_holds`: a landed question nobody judged would sit in the queue unseen by the GM. The check reads the features whose
`gm-review.jsonl` the change carries, against the base that change is judged on, so one task's hand-in is not refused for another's
question. A question since judged on `develop` or `staging` is settled: the check asks whether it was judged, not which copy of the row the
push carries. A filing holds back only the feature with a question the filing adds, because the same row would refuse the promotion that
carries it. A line of the file that does not parse is passed over, so one broken line does not hide the rest. To pass, dispatch
`escalation-check`, then run `make gm-escalated`. A question marked reviewed by `make gm-reviewed` is no longer owed either, though nobody
judged it. That is for a question the GM has himself answered before it was judged, since his agreement in conversation is his review
(`review_recorded`). A session does not mark a question reviewed to pass: it judges it.

`kept_named`: a kept question is told to the GM in the turn it is kept, or he would have to go and look for it. The Stop holds the main
session alone. A session the lane's runner started, or another session's child, is not held, because it is not the session that talks to the
GM; a subagent's final message is not judged either. It reads every feature's `gm-review.jsonl` in the tree the session stands in, whichever
session kept the question, and no other tree's; no source explains that boundary. The Stop refuses once a message, so a turn can always end.
An older kept question is not asked for again; `make gm-review` holds it. It has no escape beyond the second attempt. Two faults of the
code: an id that only begins a longer one, `432#1` in `432#12`, counts as named; and so does an id that stood in an earlier
message of the turn and not in the final one.

`ready_task_named`: his question was told to him when it was kept, before there was anything for him to look at, and nothing else says
that the time has come. It covers only a task with a wait on other tasks written on its line: one with none was his from the turn its
question was kept, which `kept_named` tells him. Once a task, because he needs to hear it once: the task is told again only if it
leaves the list, by `make gm-reviewed` or by its question closed, and becomes ready afresh. It reads the coordinator's tree wherever
the shell stands, since the main checkout is days behind and there a question he has answered still reads open. It holds the main
session alone, as `kept_named` does. A list that cannot be read refuses nothing: this is a notice.

`box_follows_rows`: the box is what shows a landed feature still has something for him. One box stands for all the rows, and a feature with
no row for him has none. A row added after he reviewed the rest opens the box again, since he has not seen that row. `make gm-reviewed`
ticks a box with or without `[lands-open]`, so no box stays open over reviewed rows. The box holds no landing, since waiting for him is what
this decision ends. A feature with no `tasks.md` is given one with the box alone. The standalone tasks' home is no feature and never closes,
so its rows have no box.

`pending_state`: it tells a feature whose work is done from one in progress. It asks for an unreviewed row, because a box with no row behind
it has nothing for him. The box is no task of the feature's: it says what waits for the GM, not what work is done, so a feature that has no
other task stays filed. Whether that feature is closed is `docs/process/FEATURE_CLOSES_WITH_REPORT/`'s.

`decisions_listed_first`: his decisions come from the kept questions alone: one source, written by the tools, so none is missed. A row
of the research ranking held behind other work is listed apart, since it waits on that work and not on him. `F=` lists one feature's rows, and
`EXPLAIN=1` gives each row in full.

`review_recorded`: his agreement in conversation that a row needs no more action is his review, so a session may record it with his words,
two or more; no source explains the number. A one-word `WORDS=` is refused before any row is marked, with no escape: give his words in full.
With `WORDS=` left out, the review is recorded and no words are kept. `ROW=` is for one row settled while the others wait. The command
`docs/process/feature-work/part-3.md` gives for a row he discussed has no `ROW=`, so it records his words on every unreviewed row of the
feature; no reason is recorded. Ticking the box can close the feature, so there the closing check of
`docs/process/FEATURE_CLOSES_WITH_REPORT/` is asked first, and a refusal marks no row. `OVERTURN=` is excepted from both: on the last
waiting row it writes the new row and marks the old one reviewed before the closing check can refuse, and it goes through with any `WORDS=`
dropped and nothing said. No reason is recorded for either. A row marked with his words first keeps them when it is overturned.

`overturn_moves_row`: the feature has landed, so what he overturns is new work, and an open feature is where work is done. The one row is
marked reviewed; the others still wait, since he has not spoken of them. The row's own
feature, a closed one or none as `TO=` is refused before anything is written, with no escape: name another, open one.
