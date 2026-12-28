# The question list for a measurement

The GM signed this list off on 2026-12-22 (495 T43), with the additions to questions 3 and 9 and the lighter way for a quick count. `make
task-add` writes its questions into each new task of the type Measurement (S1089), read from this page; `make decide` and the hand-in ask for the answers (S1090).

A measurement is work whose result is a figure someone will rely on, or a change to a tool that produces such figures
([types.md](types.md)). There are eleven questions. The first two are asked before the work starts, because the answer may be not to do
it. The eleventh was added on 2026-12-25 (S1546), after the sign-off. How the list did on past cases,
and which questions were left out: [measurements-tried.md](measurements-tried.md).

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer, and neither is a
review nobody asked for. The rules are in [answering.md](answering.md). A bar marked GUESS has not been measured.

| # | The question | When | One figure | An analysis | Two compared | A tool |
|---|---|---|---|---|---|---|
| 1 | What will be decided from it? | before | yes | yes | yes | yes |
| 2 | Can something already tell us, and is it worth what it ties up? | before | yes | yes | yes | yes |
| 3 | What exactly is being counted, and does the name say so? | after | yes | yes | yes | yes |
| 4 | Which cases were counted, out of how many, and what was left out? | both | yes | yes | yes | yes |
| 5 | Is everything in its right place, and do the parts add up? | after | yes | yes | yes | yes |
| 6 | Are the two things compared alike? | both | no | no | yes | no |
| 7 | Is every number measured, or is one a guess? | after | yes | yes | yes | no |
| 8 | Could one odd case or chance explain it, and how much of the whole is it? | after | yes | yes | yes | no |
| 9 | Can someone else get the same figure, and has anyone checked it? | after | yes | yes | yes | yes |
| 10 | Is everything that was asked answered, and the rest written down? | after | yes | yes | yes | yes |
| 11 | What should it take, and how far from that is it? | both | yes | yes | yes | yes |

**An analysis** is a measurement whose result is a judgment and not a figure alone: why, whether it is worth doing, what it should be. It
answers what one figure does, and its builder stays on the session's model where a plain figure's may not (the setting `builder-model`).

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less -->
**A quick count** answers questions 1, 3, 4 and 10 alone, and 11 as well where it reports a cost (`SORT="quick count: 11"`). It is one
figure, with nothing compared and no tool made or changed.

**A figure the session tells the GM in a message** belongs to no task, and is asked one question, 3: does the name still say what was
counted, and is the number measured or a guess?

# The questions

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
<!-- PROCESS: NO_SINGLE_MEASURE_IS_THE_AIM.second_thing_named -->

## 1. What will be decided from it?

- **SETTLED BY**: one or two sentences, before the start: the decision, the figure of what should get better and that of at least one thing
  that must not get worse (no single measure is the aim, `NO_SINGLE_MEASURE_IS_THE_AIM.second_thing_named`), and which answers lead to
  which choice. Also the tasks that wait for the result, and what it waits for itself. If nothing will be decided, it is not done. Then
  which of two it is, by what a wrong choice would cost, whom it reaches, how soon it would show and how it is undone. **Guess and
  check**: cheap, soon seen and undone in one step, so the change is made and watched, and not measured first. **Measure twice, cut
  once**: it costs real time or tokens, harms what others share, or is dear to undo, so it is measured before. Where two things are
  compared, also the smallest difference that would matter, and how long a run must be to see it against the scatter there is anyway:
  `make how-sure MATTERS=<it>`. And does the choice rest on a cost or a state that we are already working to change? If so: the task or
  the goal that is changing it, the figure aimed for, and what the choice would be at that figure.
- **DEEPER WHEN**: another figure could stop the work, as memory did below. Then give that figure its limit before the start as
  well. Or the run that is needed is longer than can be had: then try the two by turns, or say before the start that it will not settle it.
  Or the choice would come out otherwise at the figure aimed for: then rest it on something that does not move with that cost, or make it
  for now only, and say at what figure it is made again.
- **What happened**: more builders at once were tried, and taken back over memory. Tasks finished, the thing we wanted more of, was not
  the figure that decided. And the builders were held at 6 for a measurement that nothing called for: going to 8 was one command to undo.
  And the size under which a change skips its review was to be set by weighing today's costs. The GM, 2026-12-26: "you're comparing current
  costs which we know are excessive and we're trying to get down." It was set by how often a review finds something instead (S1836).
- **It would have caught**: those trials, before they began; the wait at 6; and that weighing of costs.
- **From**: RN-072; the filing checklist's third item; row 7 of `make question-misses` (S2116). Answers RN-072. Answers RN-228.

## 2. Can something already tell us, and is it worth what it ties up?

- **SETTLED BY**: `make settled ASK="<words>"` first: is it settled, what has moved since, and would another answer change what we do? SETTLED, or
  no change: it is not measured again. Then the tools and records looked at, by name, and what each could not say. Where the result is to choose a design, a
  size or a limit, also how the tool, the language or others settle it, with the source and its date. For whatever is run over past data or builds code, a
  tool or script of the task's own too: how many runs the task will need (the windows, times each change of what counts) times the minutes
  of one, the first timed on one short window.
  <!-- PROCESS: DECISION_RECORDED_WHERE_MADE.outside_practice_dated -->
  <!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.own_tool_runs_multiplied -->
- **DEEPER WHEN**: the runs come to over 10 minutes in all (GUESS), or code would be built more than once. Then, before the rest, the tool is
  made quick (it reads less, or one pass serves every window), or it is tried on one short window alone until the rule of what counts
  stands (question 3), and the full windows are run once after that.
- **What happened**: one measurement was still building the whole project, over and over, more than an hour and a half after it began.
  It probably slowed the other builders too. Done the other way, 9,507 tests were timed from what the test tool already prints.
  And S2455 waited 39 of its 94 minutes on its own tool, over all its windows again at each change of what counts.
- **It would have caught**: the repeated builds, which ended at one run of each kind; and most of the 39 minutes.
- **From**: RN-084, RN-143, RN-203, RN-207. Answers RN-056. Answers RN-084. Answers RN-203. Answers RN-207.

## 3. What exactly is being counted, and does the name say so?

- **SETTLED BY**: one sentence saying what is counted and what is not, and three of the things counted, read by hand. That sentence is
  laid beside the name the figure has wherever it is told to anyone. The name must not say more, or less. A message to the GM is one such
  place: whoever writes it lays the name used there beside what was counted, and says of the number where it was read, or that it is a
  guess. Each figure of time also says whether the work waits on it, it runs beside the work, or that was not measured; rows go by what
  the work waits on, and the kinds are never added ([part 1](../measurement/part-1.md), section 3; the GM, 2026-12-23, RN-243).
- **DEEPER WHEN**: the result is a surprise, it makes someone or something look bad, or one of the three does not fit the
  sentence. Then read about ten. Or the runs pass question 2's 10 minutes: then the sentence, with its three cases, stands in the plan section
  before the first long run, and that run waits for the plan review's word on it, where a review is owed.
- **What happened**: a report's "compiles" left out the code checker's runs and the builds made in advance. The GM noticed, because it
  showed fewer compiles than test runs. And the GM was told that three repairs had cost "perhaps 45 to 90 minutes", a guess beside
  measured figures (question 7).
- **It would have caught**: that report, when it was written; and that message, before it was sent.
- **From**: RN-009, RN-142; the GM's "what we are measuring". Answers RN-009. Answers RN-060. Answers RN-131. Answers RN-142.

## 4. Which cases were counted, out of how many, and what was left out?

- **SETTLED BY**: how many there are, how many were read and how they were chosen; the period, with its start and end; one line on
  what was left out, and whether the count can still change.
- **DEEPER WHEN**: what was left out would push the answer one way, such as costs that come later or work that was rescued by
  hand; or the decision is close and rests on a sample. Then count what was left out, or give the figure as a range.
- **What happened**: a check was priced by the 3 faults that got past it, and not by the 20 it had caught.
- **It would have caught**: that price.
- **From**: RN-019, RN-062, RN-112, RN-171; conversion 20; the filing checklist's second item. Answers RN-019. Answers RN-062.

## 5. Is everything in its right place, and do the parts add up?

- **SETTLED BY**: the parts added together, beside a total found another way; how much could not be placed; and the largest part
  beside the most it could possibly be.
- **DEEPER WHEN**: the two totals differ by more than one part in twenty (GUESS), what could not be placed is large enough to
  change the answer, or a part is at or over the most it could be. Then read what is behind that difference, and nothing else.
- **What happened**: 648 lines about one tree's runs were filed under no task, so a report on that work missed them.
- **It would have caught**: the missing lines, as runs that belonged to nobody.
- **From**: RN-131, RN-142, RN-144. Answers RN-009. Answers RN-131.

## 6. Are the two things compared alike?

- **SETTLED BY**: one line for each side: what its minutes hold up, the size of the work, how much else was running, which model did
  it, and, for a time, the processor and disk load it was taken under (`make measure-compare` and `make how-sure` print both). One line on what else changed between the two (`make how-sure` lists the settings that moved).
- **DEEPER WHEN**: the two lines differ. Then compare only the cases that are alike, or try both ways by turns or at random. If neither can be
  done, say so, and do not rest the decision on it. Only where the decision would be costly to undo, one other agent is asked:
  what else could explain this difference?
- **What happened**: minutes that held up the next task were set against minutes that held up nothing. A good change was nearly
  dropped.
- **It would have caught**: that comparison.
- **From**: RN-008, RN-013, RN-016, RN-036, RN-037, RN-040, RN-048, RN-075, RN-076, RN-080, RN-106, RN-110, RN-145, RN-147, RN-148,
  RN-150, RN-152, RN-153, RN-159, RN-165; reversed: check-tier-checks, likeness-test-bands. Answers RN-008. Answers RN-013.
  Answers RN-016. Answers RN-036. Answers RN-037. Answers RN-040. Answers RN-041. Answers RN-075. Answers RN-080. Answers RN-145.
  Answers RN-165.

## 7. Is every number measured, or is one a guess?

- **SETTLED BY**: beside each number, where it was read, or the word "guess". A number told from memory is a guess.
- **DEEPER WHEN**: the decision rests on a guess. Then look it up, or measure it if no record holds it. A guess that nothing rests
  on stays a guess, and says so.
- **What happened**: three repairs were said to have cost 45 to 90 minutes, in the same breath as figures that had been measured. They
  had cost about 25, and the records to show it were on disk.
- **It would have caught**: the 45 to 90 minutes.
- **From**: RN-046, RN-059, RN-060; conversion 6, conversion 10, conversion 18, verdict 4. Answers RN-037. Answers RN-046. Answers RN-060.

<!-- PROCESS: SETTING_CHANGED_WITHOUT_TASK.limit_read_at_each_value -->

## 8. Could one odd case or chance explain it, and how much of the whole is it?

- **SETTLED BY**: the middle value and the largest one beside the total, the total without its largest, and the share of the
  whole. For two things compared, also the word of `make how-sure`: BETTER, WORSE, THE SAME or CANNOT TELL, with its range.
  Where the figure is to set a limit (lines, minutes, sizes), each case goes in by its own value, never by ranges chosen beforehand. The
  share is read under every limit it could be, and at the limit itself from the cases close to it, both with error bars. An assumption
  never outweighs a count.
- **DEEPER WHEN**: one case is more than a third of the total (GUESS), or the difference found is small. Then read that one case;
  or measure the same thing twice with nothing changed, to see how much it varies. Or the word is CANNOT TELL: write that, never "no
  difference", and either run as long as the command says or decide on something else, and say on what. Or few cases
  stand near the limit, or it moves when the cases are drawn again: then tell it as a span, with what would narrow it.
- **What happened**: 12 builders were called no better than 8 on two hours, 18.8 tasks an hour against 18.5. Seven other stretches as
  long, that same day, ran from 11.8 to 28.9. And one test that hung was 273.5 of 317 minutes, and the wrong cause was named. Another time repairs were said to
  take more builder time than new work. They took 3%. And a change was let off its plan review under 50 lines because the reviews had been counted in
  ranges, one of them 50 to 99. That range too was under both bars, with serious faults in 3% against 5% and edge cases in 10% against 20%. It
  was kept out on an assumption that blocked changes had doubled in size. The GM made it 100 the same day, but whether the line lies at 66,
  75 or 125 no range can show (S1978 reads it).
- **It would have caught**: all four.
- **From**: RN-021, RN-022, RN-046; the GM, 2026-12-26 (S1861, S1979); declined: rust-compile-levers, build-levers. Answers RN-046.

## 9. Can someone else get the same figure, and has anyone checked it?

- **SETTLED BY**: the one command that gives it again, and where it is explained. For a new or changed tool, also a small case whose
  answer is already known: what the case is, its answer, and what the tool gave.
- **DEEPER WHEN**: someone is about to act on it and the act would be costly to undo, or it goes against an earlier figure. Then
  someone other than its maker goes back to the source of that one figure, and says what they found.
- **What happened**: three figures from one report were relied on and had to be corrected by later builders. And in one month 249
  scripts were saved, and no later measurement ran one as a tool.
- **It would have caught**: the three figures, when they were first relied on.
- **From**: RN-055, RN-056, RN-062, RN-063, RN-099, RN-100, RN-185. Answers RN-056.

## 10. Is everything that was asked answered, and the rest written down?

- **SETTLED BY**: each part of the request, with where its answer is. Anything not answered, with its own task. What was decided,
  including what was turned down, with the deciding figure before and after. A setting is put back on that figure, or on a limit named
  before the start, and on no other.
- **DEEPER WHEN**: something was turned down. Then its record also says what would change our mind. Or something will rest on the answer: then it
  goes into `.settings/results.json` with the figures it held under (`SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near`).
- **What happened**: two tasks were marked done by measurements that had finished neither. Three ideas were measured and
  dropped, with no record until the GM asked.
- **It would have caught**: all five.
- **From**: 461 T83 and T148 (the measurement builder's page, since taken out); RN-136; the filing checklist's first and fourth items.
  Answers RN-072.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->

## 11. What should it take, and how far from that is it?

This is asked of the work measured, where the figure is a cost in time, memory or processor time, and of a tool that reads logs or
transcripts.

- **SETTLED BY**: before, what it should take, with the arithmetic, from what the work must read, keep and print, and never from an old
  figure. After, what it does take, how many times above that it stands, and what accounts for the rest. Where the figure is no cost and
  the tool reads no logs, one line naming what is reported or read instead. For a time, also what it takes on a quiet machine
  ([quiet-times.md](../quiet-times.md)): above that is the load, below it the step (`TIME_THE_GOAL_COUNT_THE_GATE.three_times_weighed`).
- **DEEPER WHEN**: it stands ten times or more above, or a rest is not accounted for. A tool made here is then mended before it lands, or
  the task that goes on is named; for work only measured, that gap is one of the findings.
- **What happened**: a report on the tasks' time kept about a million lines in memory to print totals (S1543).
- **It would have caught**: the first version of that report, before it landed.
- **From**: RN-258. Answers RN-044. Answers RN-258.

# What becomes of the filing checklist

From 2026-12-18 a measurement answered four short questions in place of a review of its plan. This list holds all four, so since S1104
nobody is asked both:

| The filing checklist's item | Here |
|---|---|
| Every figure the line names | 10 |
| The population and the share sampled | 4 |
| What it must run before | 1 |
| What is left and where filed | 10 |

The GM signed this off on 2026-12-22. So:

- **For a measurement**, this list takes the checklist's place. Its file says so in one line, and once the list is answered no plan
  review is owed.
- **For other work that changes no code**, such as a written rule, the checklist stays. Most of this list would make no sense there.
- **A measurement that changes code**, as a new reporting tool does, keeps its plan review and answers this list as well.

# What the GM settled

On 2026-12-22 he accepted what the draft suggested, and left the rest to us:

1. **Question 3 is also asked of a figure the session tells him in a message.** It is one question there, not ten. Since
   2026-12-27 its answer also says whether the number was measured (530 T14, RN-060).
2. **A new or changed tool is run on a small case whose answer is already known** (question 9). Other measurements are not asked it.
3. **A quick count answers 1, 3, 4 and 10 alone**, which already hold the filing checklist's four items. The draft had no suggestion
   here, and this is the lighter way. The first twenty tasks that carry a list will show whether it is enough.
