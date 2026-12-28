Findings, questions and offers reach the GM only after an independent check has filtered them

- `review_filtered`: a `settlement-review`, `building-review` or `size-audit` the session dispatches owes the filter, an
  `escalation-check` dispatched on the draft. Once the review is back, the turn's end is refused, once a review, until the filter
  is dispatched. Relaying nothing: dispatch the review with `ESCALATION_OK="<why>"` in its prompt.
- `disposed_review_passes`: a returned review whose own ledger rows dispose of every finding owes no filter. A row from
  2026-10-11 on says how each was disposed: fixed, verified, accepted with a reason, filed, or nothing found (the row
  names no finding, or its verdict is clean). One left for the GM still owes the filter.
- `question_filtered`: a final message that puts a question or a decision to the GM, no filter dispatched since his last message,
  is refused, once a message. Dispatch `escalation-check` on it and send what it keeps; no escape. A table's cell or a list's label that
  only describes a kind of question (`Something needs your answer`) passes, and so does a line
  that names an `urgent` question by its id: it is said first and judged after.
- `offer_significant`: an offer to change a decision already made is no question. A final message carrying only offers, no filter
  dispatched since his last message, is refused, once a message, with the significance test: the filter keeps an offer only where
  the decision might otherwise have been put to him as a question. A line on the usage cap that asks for a new number is no offer. No escape.
- `required_fix_cut`: the filter cuts an item whose only choice is whether to carry out a fix the work cannot move on without;
  the session carries it out. No escape.
- `answered_question_cut`: the filter cuts a question that our documentation or history already answers; the session does as they
  say. Where it has a specific reason not to, the departure and its reason are the item, judged as any other. No escape.
- `one_off_owed`: a turn that puts a one-off off (`I'll amend X once it lands`) is held until `make owe NOTE= WHEN=` has it on the owed
  list. It passes where a background job or agent, a hand session it started or a task filed that turn carries the work. Already done:
  `make stop-pass RULE=owed WHY=`, the reason under 100 characters (GUESS). An item past its date holds a Stop, at most once an hour (GUESS), until `make owed-done ID=`; no
  escape. A filing put off is held too: file it in that turn, since `make owe` refuses it
  (`COORDINATOR_KEPT_AWAKE.wait_for_conditions`).
- `gm_news_kept`: a helper's `GM:` line (`COORDINATOR_KEPT_AWAKE.desk_answers_first`) is written on the owed list by the runner and wakes nobody;
  `GM NOW:`, for work that stands still, is written there and then wakes the session. News on a matter already there, by half (GUESS) of the
  shorter text's words, takes its place. It is told at the GM's next message, whose prompt names all of it, or 4 hours (GUESS) on. It leaves the list by itself, at the Stop of a turn that showed the GM a message with a third (GUESS) of its words or more, and where it
  asks something, a question with a third of that question's: any text of the turn, whoever started it. Told without that question it stays, and says so. News they have answered
  closes by `make owed-done ID= ANSWERED="<their words>"`: two words or more of a message of theirs since it came, or all of one, looked up in the
  transcripts; or, answered in another session, words of that session's message that name the GM. `NOTE=` alone is refused. Once due it is named
  first at every prompt, and holds a Stop once an hour.
- `standing_change_ruled`: a promised change in how the session works (`from now on I ...`) is held until `escalation-check`
  (`MODE: PROMISE`) has ruled it and `make promise-ruled` recorded that, one recorded ruling ending the hold for every
  promise then open; ruled NOT ENFORCED, the message says it is an intention and no guarantee. No such change in
  the line: `PROMISE_OK: <why>`.
- `lapse_mended`: a final message that answers the GM, admits a lapse of the session's own, or names a fault of a tool or a
  process, and says nothing that mends it is held, once a message, some seconds after the turn's end: the session is woken with the
  sentence. Models read for it. Tell him the fix in hand, the task that holds it, or why nothing is owed; where they are wrong, go on
  and say nothing of it. No escape.
- `correction_names_question`: where the GM's own words correct the aim or the way of a piece of work, models say so once the turn has
  ended and a row opens in a kept record (`make question-misses`). It wakes nobody and holds no Stop. At most once a day the lane's runner
  starts one helper (`question-miss`), which answers every open row by `make question-miss`: the question of `docs/process/question-lists/`
  that should have caught it, and why it missed; the task that adds or rewords one; the row whose cause it shares (`JOIN=`); or, as `NONE=`,
  why his words correct nothing. A row open two days files a task, helper or none. The answers are one page, its path told to the
  session once. The same correction said again within a day joins its row. The second miss of a question files the task that rewords it, and its
  count starts again.
- `complaint_proved`: a complaint of the GM's is closed by a test of what they see, never by its fixes landing. Where two reads of their words
  agree that they complain of what they see again and again, a row opens in a kept record (`make complaints`), or the one on record is raised
  again. Each moment is a message of theirs, found in the transcript, at its own time: words that are not in it are refused, and
  a moment that held wrong ones takes the right ones. Its number is chosen before any fix, runs at each moment they complained, and is refused where it calls one good; a reader who did
  not choose it then looks for the cheapest change that would pass it and leave them as annoyed. Only then are its sources counted, each with its
  task or why it is left. Once every task is ticked on `develop` the number is taken again by itself; past its bar the row goes back to its
  sources, and within it a reader who built none of it sets out to prove the thing not done. Only that reader's `DONE` closes it, or the GM's own
  word drops it. Raised again after its number passed, it starts over, and that number is refused. The lane's runner starts the two agents
  (`complaint-count`, `complaint-read`) and wakes nobody. A final message that calls an open one done is refused, once a message; no escape.
- `unasked_turn_quiet`: the GM is shown everything the session writes, in a turn they did not start (a job's end, a hook's wake, a timer, a
  message of another session or of a helper) as in their own: no hook takes a word off the screen. Where such a turn opens, the prompt
  hook tells the session so, and to say only what is news to them, else to end in a word (a hook's wake: in its verdict, below). The Stop rules here judge every such message. Its
  quiet is made by fewer wakes: `make screen-turns` counts the turns an hour that drew a line, `make session-turns` the words
  (`STATUS_LINE_SAYS_EACH_ONCE.busy_day_said`).
- `wake_said`: where a hook wakes the session (the bare "Stop hook feedback" on the screen), the prompt hook shows the GM what came,
  `Woken: <the first thing its text asks>`, cut at 160 characters (GUESS), the rest counted. The session is asked for one line on it,
  `NEEDED: <what it had it do>` or `NOT NEEDED: <why>`, under 120 characters (GUESS). `make session-turns` counts both kinds, on
  whichever line of a text the verdict stands.
