A question list is answered with as much care as each question asks for, and a feature's own questions once a phase

The lists stand in `docs/process/question-lists/`. Each question has a `SETTLED BY` line, the cheap look, and a `DEEPER WHEN` line.

- `cheap_look_first`: whoever answers does the cheap look, writes a sentence or two on what they saw, and stops if that settles it.
- `deeper_for_a_listed_reason`: they go further only for a reason the question's `DEEPER WHEN` gives, only as far as it says, and write
  down which reason it was.
- `agent_only_where_asked`: they start no other agent unless the question itself says so.
- `answer_can_be_looked_up`: an answer names a decision, a test, a line in a log. "Yes" or "no" alone is not one.
- `unsettled_is_said`: where the cheap look does not settle it and no reason to go deeper fits, the answer is "not settled" and what
  is missing. The reviewer decides.
- `small_work_asked_less`: a small change to a hook answers question 1 of `hooks.md` and those it touches, and names them; a small
  change to a check answers 1 and 5 of `checks.md` and those it touches, and names them (a GUESS); a quick count, one figure with
  nothing compared and no tool made or changed, answers 1, 3, 4 and 10 of `measurements.md`; a figure told to the GM in a message is
  asked question 3 of that list alone. No other list has a lighter way: small work there answers all the list asks of its kind.
- `attached_at_filing`: `make task-add` writes the questions of a Hook or a Measurement into the task's file, those the list's table and its
  lighter way ask of the sort of work that `SORT=` names (`SORT="changed"`, `SORT="small change: 5 10"`, `SORT="quick count"`). A filing
  that names none is refused with the sorts there are. A tier review's carry is asked for none and gets the whole list, each question with
  the sorts it is asked of. A Speed-up, or any task given `PERF=1`, gets the questions of `speed-ups.md`, those for map work where its types
  name Map too, and is asked no `SORT=`. The other types' lists are attached from S1090 on.
- `shape_asked_once_a_phase`: the ten questions of an overhaul or of a changeover are answered once for the feature, at the gate where
  each phase ends. A changeover replaces the way something works while work goes on: settle the new way, build it, move over,
  delete the old. A task answers its own types' questions and what the phase adds.
- `overhaul_proven_before_rollout`: an overhaul, one change made many times over, goes design, one reference change the GM has said yes
  to, trials one at a time under a stopping rule agreed before the first, then the rollout on his word.

No tool refuses an answer yet: whoever answers holds to the rules. A list missing by mistake is added to the task's file by hand.
