Work lands before the GM reviews it, and what waits for him reaches one queue through one door

- `rows_by_tool`: a finding accepted with a reason (`make accept F= FINDING= REASON=`) and a known drift (`make claims-known`) are written
  by those tools, never by hand, and ask him nothing: each stands where a ruling does. A feature's `gm-review.jsonl` takes no new row.
- `rulings_stay_logged`: every other ruling and fix of the round arbiter stays with its task
  (`ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_beside_its_task`).
- `for_gm_asked`: a ruling asks the GM in its `for_gm` field. One whose `why` or `what` hands him a decision without it is refused;
  put the question in `for_gm`. A fix the session declines becomes a question by itself.
- `one_list_outside_git`: every question to him stands on one list for the whole project, in the git common directory, never in a
  tracked file. `make gm-question Q= SOURCE= LEVEL= [ABOUT=] [WAITS=]` asks one and prints its id, `Q<n>`. It holds no landing.
- `level_given`: `LEVEL=urgent` where something is lost while it waits, `normal` where something waits on his answer, `know` where it
  is decided and he need only have seen it.
- `question_judged`: a question (`make gm-question`, `for_gm`, a declined fix) is written owed `escalation-check`, which judges its level
  too. `make gm-escalated ID= VERDICT=KEEP|CUT REASON= [LEVEL=]` records the verdict: KEEP makes it the GM's, CUT closes it. An `urgent`
  one is said to him first and judged after.
- `decided_then_told`: work does not stop for him where the arbiter, a checklist or the session's judgment can settle the matter: decide
  and go on. A close call is then filed `LEVEL=know`.
- `whole_list_on_return`: he is back when he writes three hours or more after his last message, or says so. The answer to that message
  carries the whole open list, most urgent first.
- `said_until_answered`: an open question is said to him again, by its id with the question: an `urgent` one in every answer to him and
  at least hourly while he is about, any other in the first answer to him of each day. A final message that leaves out one that is due is
  refused once. Never refused: a `know` one, which waits for his next message; and, while an `escalation-check` is out, at most 10
  minutes, one not yet judged that is not `urgent`.
- `answer_closes`: when a message of his answers a question, close it with `make gm-answered ID= WORDS= WHERE=`, his words written first
  into the task or file they change. One that events have settled: `make gm-overtaken ID= REASON=`. A final message that neither closes
  nor names a question his message may answer is refused once, a `know` one excepted.
- `seen_by_his_word`: a question is not seen because it was sent. `make gm-seen IDS= WORDS=` closes `know` ones when he says that he has
  seen them; any other waits for his answer.
- `ready_task_named`: a task held for the GM becomes his when the tasks it waits on have landed and his open question is all that holds
  it. A final message that does not name it is refused once a task. Name its id, `<feature> T<n>`, and that it is his now. No escape.
- `box_follows_rows`: no box says that he is waited for: the unreviewed row alone does, and no tool writes one. A box that an older
  `tasks.md` holds keeps no feature open once no row waits.
- `pending_state`: with no task open and a row unreviewed, `make open-features` reads `done - GM review pending`. It holds no landing.
- `decisions_listed_first`: `make gm-review` lists his kept questions, each with its level and when it was last said to him, then the
  owed ones, then the rows he may read.
- `review_recorded`: `make gm-reviewed F=` marks the rows reviewed, through the closing check where that ends the feature; `ROW=` marks one row alone, and on the last
  that waits does as `F=` does; `WORDS=` keeps his words
  on each row it marks, an overturned one too. A line of the file that does not parse is kept as it stands. It closes no question.
- `overturn_moves_row`: `make gm-reviewed F= OVERTURN=<row> TO=<feature>` turns a row into an open row of another, open feature.
