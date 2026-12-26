A feature lands with the GM's review still open so that work does not wait on him, and he reads the rows when he chooses. He reads the
queue only while it is worth reading, so it takes few kinds of row, and a question passes an independent check before it is his.

`rows_by_tool`: a question waits on him and is closed by his answer, while these rows wait on nothing, so the two are kept apart. An
accepted finding and a known drift are rows he may read and overturn, not decisions, so neither passes `escalation-check`. One writer adds
the row and the box together, so no row waits without its box. Two other tools touch the files: a task's move copies its rows to the
feature it moves to, with the box, and `make tick` ticks the box where no row waits. An acceptance's reason is two words or more, because
the GM reads it; no source explains the number. A shorter one is refused, with no escape: write the reason. A hand edit of the file is not
refused by this decision's code.

`rulings_stay_logged`: a ruling binds the session and is no question, so a row for each buried the few that were. It covers every
ruling, whatever fired it, and every fix built.

`for_gm_asked`: a question written into a ruling's prose reached nobody, since no list reads prose. The refusal looks for fixed phrases,
in any case: "the GM's to decide", "the GM's call", "the GM's question", "the GM's decision", "for the GM to", "held for the GM", "the GM
must decide", "the GM should decide" and "GM's choice". They were drawn from the audit's rows that handed him something. Other wording
passes. It has no escape: move the question to `for_gm`, or reword a sentence that asks him nothing. A declined fix is a question because
not building what the arbiter ordered wants his decision.

`question_judged`: the check stands between the session and the GM because the session that raises a question is the one that thinks it
matters. A question is four words or more, a sentence he can answer; a verdict's reason is two words or more. No source explains
either number. A shorter one is refused, and so is a verdict on a row already judged or on a row that is no question. None has an escape.
The arbiter's `for_gm` and a declined fix are asked at `normal`, since each waits on his answer.

`one_list_outside_git`: he asked for one list outside version control, not one a directory. In git, a question's state differed from
branch to branch: one he had answered stood open in a tree behind, and an owed one stopped another task's landing. The git common directory
is the one place that every worktree shares and git does not track. The list is a log of events that are only added, so two trees that write
at once lose nothing. It is backed up nowhere: a container lost takes the list with it. The questions still open in the old rows come
over by themselves under their old ids (`449#8`), read from the coordinator's tree alone, since another can stand behind it.

`level_given`: he asked for three. One level either nags him over what he need only know or lets go what is costing tokens. No level is
taken by default, because whoever asks knows what waits. An `urgent` one is judged after it is said, since the check takes minutes in
which the loss goes on; escalation-check's level then stands in place of the asker's.

`decided_then_told`: 26 tasks stood held for him on 2026-12-25, and most of the questions behind them had been settled without him. No
guard reads for this: escalation-check cuts such a question, with "decide it, go on".

`whole_list_on_return`: he starts long work, leaves, and comes back asking how it goes; he named that as the time to raise what is open,
all three levels. Three hours is a GUESS (`L7R_GM_BACK_S`). His words for a return are matched too, by a fixed list of phrases, since he
can be back sooner; another wording passes, and the daily list is the floor under it.

`said_until_answered`: nothing counts as heard because it was sent, since a message in a long session is easily missed. The Stop records
each question that a final message puts to him: a line with its id and more than five words (a GUESS), because a bare id asks him nothing.
The day is his, on his clock. The hour for an urgent one is a GUESS (`L7R_GM_URGENT_S`); the watchdog wakes the session for it, and stops
when he has been silent as long as a return takes. The Stop holds the main session alone: one the lane's runner started, another session's
child or a subagent does not talk to him. It refuses once a message, so a turn can always end.

`answer_closes`: of 19 kept questions open on 2026-12-25 he had answered 11, and nobody had closed them. So his message is read for the
id, the task or the subject of each open question, and the session is told which it may answer. `WHERE=` is refused where that file does
not hold his words, git ignores it or it stands outside the tree, because an answer kept only on the list does no work and is lost with
the list. A cut in his words is marked `[...]`. `gm-overtaken` is the session's own, with a reason of two words or more, because a
question with nothing left to decide would be said to him daily. No source explains the number.

`seen_by_his_word`: he said that being told is not having seen. His writing about something else is no word on it.

`ready_task_named`: his question was told to him when it was kept, before there was anything for him to look at, and nothing else says
that the time has come. It covers only a task with a wait on other tasks written on its line: one with none was his from the turn its
question was kept, which `said_until_answered` tells him. Once a task, because he needs to hear it once: the task is told again only if it
leaves the list, by its question closed, and becomes ready afresh. It reads the coordinator's tree wherever
the shell stands, since the main checkout is days behind and there a question he has answered still reads open. It holds the main
session alone, as `said_until_answered` does. A list that cannot be read refuses nothing: this is a notice.

`box_follows_rows`: the box is what shows a landed feature still has something for him. One box stands for all the rows, and a feature with
no row for him has none. A row added after he reviewed the rest opens the box again, since he has not seen that row. `make gm-reviewed`
ticks a box with or without `[lands-open]`, so no box stays open over reviewed rows. The box holds no landing, since waiting for him is what
this decision ends. A feature with no `tasks.md` is given one with the box alone. The standalone tasks' home is no feature and never closes,
so its rows have no box. A box with no row behind it says that something waits for him when nothing does: 26 finished features stood open
for one on 2026-12-25, so the check refuses a new one.

`pending_state`: it tells a feature whose work is done from one in progress. It asks for an unreviewed row, because a box with no row behind
it has nothing for him. The box is no task of the feature's: it says what waits for the GM, not what work is done, so a feature that has no
other task stays filed. Whether that feature is closed is `docs/process/FEATURE_CLOSES_WITH_REPORT/`'s.

`decisions_listed_first`: when each was last said shows which are being forgotten. His decisions come from the kept questions alone: one
source, written by the tools, so none is missed. A row of the research ranking held behind other work is listed apart, since it waits on
that work and not on him. `F=` lists one feature's rows, and `EXPLAIN=1` gives each row in full.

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
