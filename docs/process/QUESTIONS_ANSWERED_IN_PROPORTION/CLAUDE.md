A question list is answered with as much care as each question asks for, and a feature's own questions once a phase

The lists stand in `docs/process/question-lists/`. Each question has a `SETTLED BY` line, the cheap look, and a `DEEPER WHEN` line.

- `cheap_look_first`: whoever answers does the cheap look, writes a sentence or two on what they saw, and stops if that settles it.
- `deeper_for_a_listed_reason`: they go further only for a reason the question's `DEEPER WHEN` gives, only as far as it says, and write
  down which reason it was.
- `agent_only_where_asked`: they start no other agent unless the question itself says so.
- `answer_can_be_looked_up`: an answer names a decision, a test, a line in a log. "Yes" or "no" alone is not one.
  `make plan-section` says which forms `make decide` takes while an answer is still to be written.
- `unsettled_is_said`: where the cheap look does not settle it and no reason to go deeper fits, the answer is "not settled" and what
  is missing. The reviewer decides.
- `small_work_asked_less`: a small change to a hook answers question 1 of `hooks.md` and those it touches, and names them; a small
  change to a check answers 1 and 5 of `checks.md` and those it touches, and names them (a GUESS); a quick count, one figure with
  nothing compared and no tool made or changed, answers 1, 3, 4 and 10 of `measurements.md`, and 11 where it reports a cost; each answers `aim.md` too; a figure told to the GM in a message is
  asked question 3 of that list alone. No other list has a lighter way: small work there answers all the list asks of its kind.
- `small_change_asked_none`: a small change owes no answer to any list, but the aim's where no review runs (next rule), a speed-up's
  sum in one line (`TIME_THE_GOAL_COUNT_THE_GATE.sum_judged_by_another`), and the
  questions on a process change where its task names a rule (`PROCESS_CHANGE_NAMES_ITS_RULE.block_asked`, `PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted`). Small is one to nine
  code lines (a GUESS), tests, comments and blank lines apart, or any number under the setting `small-change-lines` where the section says
  `**Small change.**` (`PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed`),
  so too where it changes tests, documents or comments alone, `specs/` apart. The tree's diff decides, at `make decide` and again at the
  hand-in, which asks for them all where the change grew. A refusal over a section with that word opens with the lines counted and the
  setting, and the builder's checks print both on a green run, with the form of such a section where the size allows it and none says so yet. Under ten lines without that word a plan review runs, is given the diff, and
  rules on the three aims by name from it and the task's line. A tick by hand has no such diff and asks.
- `new_guard_asked_two`: a small change that makes a guard, or gives one a refusal it did not have, still answers questions 4 (what it costs
  on an ordinary day) and 6 (whether whoever it stops can do what it asks) of `hooks.md`, in one line of its section,
  `**Guard.** (4) ... (6) ...`. A small change to a guard that adds no refusal owes neither. Until `make decide` asks for the line, its
  builder writes it by the form that `make builder-checks` prints with the size.
- `aims_answered_unreviewed`: a small change whose section says `**Small change.**` has no plan review, so its builder answers the aim's
  three, in one paragraph `**Aims.** (1) ... (2) ... (3) ...` or in the list, asked at `make decide` and at the hand-in; a part left out,
  or a paragraph that names nothing to look up, is refused. The paragraph is the host's alone: a task built inside that section answers its
  three in a list of its own there, and the refusal gives the form;
- `attached_at_filing`: `make task-add` writes the questions of each of a task's types into its file: the title of each question that the
  list's table and its lighter way ask of the sort of work `SORT=` names, over a place for the answer. `SORT="changed"` serves every list
  that has that sort; `SORT="Hook: new, Rule text: changed"` says whose each is; `SORT="changed: 4 6"` names the questions a change
  touches where the table says `if touched`. A filing that names none is refused with the sorts there are. A tier review's carry is asked
  for none and gets the whole lists, each question with the sorts it is asked of. A Speed-up, or any task given `PERF=1`, gets the
  questions of `speed-ups.md`, those for map work where its types name Map too, and is asked no `SORT=`; nor is
  Token-efficiency, whose list is the same for any work. `make plan-section` names a
  list nobody has begun to answer, and `LISTS=1` prints it; a list begun, and the questions on a process change, are printed at once, each
  question with what settles it.
- `aim_asked_first`: every task that is given a list is given first, once and whatever its types, the three questions of `aim.md`: is the
  complaint right, is the thing counted itself right, and does the change take the cause away or hide it. They are answered before the
  work and cannot be taken out. The plan review rules on each by name, on every task, and blocks an aim that hides a fault.
- `answers_checked`: `make decide` refuses a section while a question due before the work has no answer, and the tick, the hand-in's own
  among them, while any has none: one whose list marks it `after`, and the second place of one marked `both`, are due then. Refused too:
  an answer that names nothing to look up, "not settled" with nothing missing, a question or a list taken out.
  What more a speed-up's question 12 must say is
  `TIME_THE_GOAL_COUNT_THE_GATE.unfinished_names_next`. A list the work turned out not to need goes by a line `Questions taken out: <list> - <why>`, its reason held as an answer is. A task built inside another's section has
  its lists copied and answered there. There is no escape. A green `make builder-checks` says beforehand, as a line and no red, what the
  hand-in of the tree's tasks would refuse for: these answers, the approach's items and a process change's record.
- `reviewer_judges`: where the task has a plan review, its reviewer judges the answers and opens what one or two of them name; an
  answer that is not borne out blocks. No agent is started for it.
- `later_answers_void_nothing`: an answer due after the work, or a trial note or a list's cost in a task that still has a place for one, written after the plan review, does not void it.
- `shape_asked_once_a_phase`: the ten questions of an overhaul or of a changeover are answered once for the feature, at the gate where
  each phase ends. A changeover replaces the way something works while work goes on: settle the new way, build it, move over,
  delete the old. A task answers its own types' questions and what the phase adds.
- `overhaul_proven_before_rollout`: an overhaul, one change made many times over, goes design, one reference change, trials
  one at a time under a stopping rule set before the first, then the rollout. The GM's yes to the reference change and to the rollout is asked
  where the result is a matter of taste or has to read well to them. Where a build, a test or a count can say that it is right, that decides,
  and they are told only of trouble that changes the plan or of a cost far past what they were told.
- `mechanical_task_marked`: a task of an overhaul that only moves files, renames, or replaces one form of reference by a pattern an earlier
  task settled opens its title with `Mechanical: `, and is meant for Sonnet. The first of each pattern, and any task that decides where a line
  is cut or what a rule becomes, stays on Opus and leaves its example and its list of places. What a script can do, a script does.
  A marked task that meets a choice stops. How: `overhaul.md`, "Which model each task runs on".

The tool sees that something is named, not that it is right. A list missing by mistake is added to the task's file by hand.
