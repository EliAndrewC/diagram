# The question list for a measurement

The GM signed this list off on 2026-12-22 (495 T43), with the additions to questions 3 and 9 and the lighter way for a quick count. `make
task-add` writes its questions into each new task of the type Measurement (S1089), read from this page; `make decide` and the hand-in ask for the answers (S1090).

A measurement is work whose result is a figure someone will rely on, or a change to a tool that produces such figures
([types.md](types.md)). There are eleven questions. The first two are asked before the work starts, because the answer may be not to do
it. The eleventh was added on 2026-12-25 (S1546), after the sign-off.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer, and neither is a
review nobody asked for. The rules are in [answering.md](answering.md). A bar marked GUESS has not been measured.

| # | The question | When | One figure | Two compared | A tool |
|---|---|---|---|---|---|
| 1 | What will be decided from it? | before | yes | yes | yes |
| 2 | Can something already tell us, and is it worth what it ties up? | before | yes | yes | yes |
| 3 | What exactly is being counted, and does the name say so? | after | yes | yes | yes |
| 4 | Which cases were counted, out of how many, and what was left out? | both | yes | yes | yes |
| 5 | Is everything in its right place, and do the parts add up? | after | yes | yes | yes |
| 6 | Are the two things compared alike? | both | no | yes | no |
| 7 | Is every number measured, or is one a guess? | after | yes | yes | no |
| 8 | Could one odd case or chance explain it, and how much of the whole is it? | after | yes | yes | no |
| 9 | Can someone else get the same figure, and has anyone checked it? | after | yes | yes | yes |
| 10 | Is everything that was asked answered, and the rest written down? | after | yes | yes | yes |
| 11 | What should it take, and how far from that is it? | both | yes | yes | yes |

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less -->
**A quick count** answers questions 1, 3, 4 and 10 alone, and 11 as well where it reports a cost (`SORT="quick count: 11"`). It is one
figure, with nothing compared and no tool made or changed.

**A figure the session tells the GM in a message** belongs to no task, and is asked one question, 3: does the name still say what was
counted, and is the number measured or a guess?

# The questions

## 1. What will be decided from it?

- **SETTLED BY**: one or two sentences, before the start: the decision, the one figure that will settle it, and which answer leads to
  which choice. Also the tasks that wait for the result, and what it waits for itself. If nothing will be decided, it is not done. Then
  which of two it is, by what a wrong choice would cost, whom it reaches, how soon it would show and how it is undone. **Guess and
  check**: cheap, soon seen and undone in one step, so the change is made and watched, and not measured first. **Measure twice, cut
  once**: it costs real time or tokens, harms what others share, or is dear to undo, so it is measured before. Where two things are
  compared, also the smallest difference that would matter, and how long a run must be to see it against the scatter there is anyway:
  `make how-sure MATTERS=<it>`.
- **DEEPER WHEN**: another figure could stop the work, as memory did below. Then give that figure its limit before the start as
  well. Or the run that is needed is longer than can be had: then try the two by turns, or say before the start that it will not settle it.
- **What happened**: more builders at once were tried, and taken back over memory. Tasks finished, the thing we wanted more of, was not
  the figure that decided. And the builders were held at 6 for a measurement that nothing called for: going to 8 was one command to undo.
- **It would have caught**: those trials, before they began; and the wait at 6.
- **From**: RN-072; the filing checklist's third item. Answers RN-072. Answers RN-228.

## 2. Can something already tell us, and is it worth what it ties up?

- **SETTLED BY**: the tools and records looked at first, by name, and what each could not say. For anything that builds code, a
  guess at how long it will run and how many times.
- **DEEPER WHEN**: it would build code more than once, or run for more than half an hour (GUESS). Then do one run first, time it,
  and multiply before starting the rest.
- **What happened**: one measurement was still building the whole project, over and over, more than an hour and a half after it began.
  It probably slowed the other builders too. Done the other way, 9,507 tests were timed from what the test tool already prints.
- **It would have caught**: the repeated builds. The builder was told in the end to finish with one run of each kind.
- **From**: RN-084, RN-143, RN-203. Answers RN-056. Answers RN-084. Answers RN-203.

## 3. What exactly is being counted, and does the name say so?

- **SETTLED BY**: one sentence saying what is counted and what is not, and three of the things counted, read by hand. That sentence is
  laid beside the name the figure has wherever it is told to anyone. The name must not say more, or less. A message to the GM is one such
  place: whoever writes it lays the name used there beside what was counted, and says of the number where it was read, or that it is a
  guess.
- **DEEPER WHEN**: the result is a surprise, it makes someone or something look bad, or one of the three does not fit the
  sentence. Then read about ten.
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

- **SETTLED BY**: one line for each side: what its minutes hold up, the size of the work, how much else was running, and which
  model did it. One line on what else changed between the two (`make how-sure` lists the settings that moved).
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
- **DEEPER WHEN**: something was turned down. Then its record also says what would change our mind.
- **What happened**: two tasks were marked done by measurements that had finished neither. Three ideas were measured and
  dropped, with no record until the GM asked.
- **It would have caught**: all five.
- **From**: 461 T83 and T148 (`docs/instructions/builder/measurement.md`); RN-136; the filing checklist's first and fourth items.
  Answers RN-072.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->

## 11. What should it take, and how far from that is it?

This is asked where the figure is a cost, in time, memory or processor time, and of a tool that reads logs or transcripts. The first is
asked it of the work measured, the second of the tool itself.

- **SETTLED BY**: before, what it should take, with the arithmetic, from what the work must read, keep and print, and never from an old
  figure. After, what it does take, how many times above that it stands, and what accounts for the rest. Where the figure is no cost and
  the tool reads no logs, one line naming what is reported or read instead.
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

# Tried on five past cases

This was done on paper, from the records. All five are figures that were wrong or said the wrong thing. The first two were named in the
task, and question 3 was partly written from the second, which proves little. The other three were chosen because no question was
written from them, and each went wrong in a different way.

| Case | What went wrong | Caught by |
|---|---|---|
| **The "lint" row that was compiling** (2026-12-19) | The GM was told builders had spent 214 minutes on "Lint and format". He asked about lint in the builders. It was nearly all a check that other code still compiles. | **3**, but only if it is asked of the message to him |
| **The "compiles" that were not all of them** (451 T522) | A report showed 19 compiles and 28 test runs for one task. Two kinds of compile were missing from the 19. | **3** |
| **The reviewers who seemed too harsh** (479 T13) | Three reviewers looked much too harsh. Each time a dispute ended with the work accepted, it was counted as the reviewer being wrong. Of 8 read in full, 7 had said the reviewer was right. | **3** |
| **The wait that was always there** (494 T89) | A report's largest wait was 5,760 minutes. That is 8 builders' trees waiting for every minute of 12 hours. It counted minutes when nothing was waiting. | **5** |
| **The date that moved** (472 T24) | A tool's starting point was called exact, and its count came within 0.1% of an earlier one. The start was a date with no time, which was read as a different moment depending on when the tool was run. | **none** |

What the trial shows:

- **Four of the five were caught, but only two of the three that count.**
- **The lint row went wrong after the measuring was over.** The agent that measured it had called the row "lint, format, cargo
  check". The session shortened that when it passed the figure on. It was never a task, so a list attached to tasks would not have
  been asked. So question 3 is now asked of such a message as well.
- **The harsh reviewers** were found before anyone acted on them, by reading the 8. Question 3 asks for that reading when a result
  is a surprise, as this one was.
- **The moving date shows a gap.** Nothing here asks whether the tool itself is right, and close agreement looked like proof. It did
  little harm: the count moved by about 0.1%. But the reviewer who found it had counted again his own way, and put the tool as much
  as 11% out. That did not hold up either. Question 9 now asks for a small case whose answer is known, which might have caught it.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long ten answers take. That needs real use.

**Does the cheap look still catch them?** Each case was gone through again on paper on 2026-12-21, with the two lines each question now
has. The answer is the same four. The cheap look catches the lint row, if it is asked of the message, and the missing compiles. It also
shows the wait at the very most it could be, which sends question 5 deeper. The harsh reviewers need the deeper reading of ten.

# What was left out, and where it went

The two collections hold 23 questions under Measurement and 4 under other types that name it as well. Of these 27, 25 are in the list,
joined where they ask nearly the same thing. Two are not:

- **Are time, turns and tokens recorded as the work runs?** This asks for a tool to be built, not for care with a figure.
- **Is the limit on the thing that really runs out?** This is about setting a limit, and stands under Task handling.

Question 10 also carries one asked of every type, "is it what was asked for?", because the filing checklist already asks it here. The
others of that kind are not repeated.

# What the GM settled

On 2026-12-22 he accepted what the draft suggested, and left the rest to us:

1. **Question 3 is also asked of a figure the session tells him in a message.** It is one question there, not ten. Since
   2026-12-27 its answer also says whether the number was measured (530 T14, RN-060).
2. **A new or changed tool is run on a small case whose answer is already known** (question 9). Other measurements are not asked it.
3. **A quick count answers 1, 3, 4 and 10 alone**, which already hold the filing checklist's four items. The draft had no suggestion
   here, and this is the lighter way. The first twenty tasks that carry a list will show whether it is enough.
