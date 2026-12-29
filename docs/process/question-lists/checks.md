# The question list for a check

Written on 2026-12-25 (S1098), at the GM's word that the lists still missing be written now. He has not seen this one, and the trial of the
first lists (S1092) will tune it. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090).

A check is a test, the build that runs it, or any program that passes or fails the work ([types.md](types.md)). If an agent gives the
answer it is a Review, and if it steps in by itself while someone is working it is a Hook. These eleven questions are for a **new**
check, a **changed** one, a **standing** one that is being looked at again, and a **test** that is written or mended. They go in
order: if the first answer is "not needed", the check is removed and the rest are not asked.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer. The rules are in
[answering.md](answering.md). No question here asks for another agent. A bar marked GUESS has not been measured.

| # | The question | New | Changed | Standing | A test |
|---|---|---|---|---|---|
| 1 | What real fault does it catch, and is that worth its time? | yes | yes | yes | no |
| 2 | Have we tried this before, or has the GM ruled on it? | yes | yes | no | no |
| 3 | What harm is done if the next stage finds the fault instead? | yes | if touched | yes | no |
| 4 | Could a tool put it right, and if not, who acts on a red? | yes | if touched | yes | no |
| 5 | Does it see every case it should, and pass what is right? | yes | yes | yes | yes |
| 6 | Does one run show every failure, the quick ones first? | yes | if touched | no | no |
| 7 | Does it run again, or hold, what it has no use for? | yes | if touched | yes | no |
| 8 | Is its limit measured, and would we notice it growing slower? | yes | if touched | yes | no |
| 9 | Does the test need the real thing, and does it always answer the same? | no | no | no | yes |
| 10 | If it breaks or is cut off, can its own fix still land? | yes | if touched | no | no |
| 11 | If a limit is moved, why was it being passed, and does it still fit what it works with? | no | if touched | no | no |

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less -->
**A small change to a check** answers questions 1 and 5 and those the change touches, and names them. That is a GUESS at the right
amount, taken from the lighter way the GM settled for a small change to a hook. Question 5 is added because a check that passes for the
wrong reason looks just like one that works.

# The questions

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->

## 1. What real fault does it catch, and is that worth its time?

- **SETTLED BY**: for a new check, the fault it is for, with the date it last got through, what it cost, and what else already watches
  for it; and its entry in the audit register, with the figure that would mean "take it out" and the date someone looks. For one in use,
  its last red that was a real fault, beside the time of one run and how many runs there are in a day. A new one that reads logs or transcripts also says what it should
  take, worked out from what it must read, keep and print, and how many times above that its first version stands
  (question 11 of `measurements.md`).
- **DEEPER WHEN**: the fault has never got through; something else is known to catch it; or no real fault turns up in the last 30 days
  (GUESS). Then count its reds over those days and sort them: a real fault, a small point of wording, or the check's own mistake. The
  logs of the lane's runs are in `karo-lane/attempts/` under the git common directory. One that has caught nothing is judged on what it
  costs. Stop there.
- **What happened**: running new tests once before the code existed surprised 5 of 33 tasks and changed no design. The GM dropped that run.
  A check on formatting looked just as idle: formatting alone had sent back no batch in a week. It still went red once, and was kept.
- **It would have caught**: the early run, had anyone counted sooner.
- **From**: RN-001, RN-009, RN-032, RN-128, RN-179, RN-181, RN-215; declined: format-check-kept. Answers RN-032. Answers RN-128.

## 2. Have we tried this before, or has the GM ruled on it?

- **SETTLED BY**: one search of his rulings, the reviewer notes and the audit register: the words searched for, and what they found.
- **DEEPER WHEN**: the search finds something like it that was turned down or taken back, or a ruling on it. Then read that entry whole
  and say what is different now. If nothing is, stop and do not build it.
- **What happened**: lint was put back into the builders after the GM had ruled it out, for the third time.
- **It would have caught**: the second time and the third.
- **From**: RN-010, RN-029, RN-063; reversed: check-tier-checks. Answers RN-063.

## 3. What harm is done if the next stage finds the fault instead?

The stages are the builder's own checks, the hand-in, promotion to `develop`, and validation for `main`. A check belongs at the latest one
that can hold it (`CHECK_RUN_AT_LATEST_STAGE`). Being found earlier is not a reason by itself.

- **SETTLED BY**: the stage it runs at, and one sentence on who is held up if the next stage finds the fault instead. At validation, the
  last stage, there is nothing more to ask.
- **DEEPER WHEN**: it is to run before validation, or to move earlier. Then count how often this fault has reached `develop` and broken it
  for others, and set that beside what the check costs at each run and whether anyone waits for those minutes. Without that count it
  stays where it is.
- **What happened**: everything built on one change was tested again, which took 12.6 minutes. None of that night's seven failures was of
  the kind this looks for.
- **It would have caught**: that step, before it was put there. This is the question that comes back most in the notes.
- **From**: RN-036, RN-047, RN-048, RN-051, RN-090, RN-104, RN-105, RN-106, RN-122, RN-127, RN-157, RN-164, RN-167, RN-174, RN-175, RN-210,
  RN-213; declined: first-attempt-lint-cover-reds; reversed: review-tier. Answers RN-051. Answers RN-127. Answers RN-175. Answers RN-213.
  Answers RN-232.

## 4. Could a tool put it right, and if not, who acts on a red?

- **SETTLED BY**: one sentence on what whoever gets the red has to do. If that is always the same command or the same edit, the tool that
  writes the thing does it, and there is no check to build. If it takes judgment, name who acts on the red and what stops until they do.
- **DEEPER WHEN**: the check only reports, or the same red has come back three times (GUESS). Then read the last five: what was done about
  each? If nothing, it is made to count or taken out.
- **What happened**: a limit on the size of a file stopped the lane at least seven times in three days, for 20 to 60 minutes each. Most were
  files that only grow, and a tool could already split them. And lint ran at promotion only to report. It took 11.5% of the time, found 8
  things, and nothing used the reports.
- **It would have caught**: both.
- **From**: RN-190; reversed: check-tier-checks.

## 5. Does it see every case it should, and pass what is right?

- **SETTLED BY**: two runs, by name or by their output: one on the fault it is for, which goes red, and one on something close to that fault
  but correct, which passes. For a check that looks through files, also how many things it looked at, beside how many there are. For a
  test, what would have to break for it to fail.
- **DEEPER WHEN**: it finds things by how they are written, it was wrong once already, or it says it looked at nothing. Then search for the
  other ways the same thing is written, by hand and by our own tools, and give each a case in its tests. For a fix to a check, search the
  other checks for the same mistake too. If it is for faults we have had before, also put one of those back and see it caught.
- **What happened**: two references were written in a way no check reads, and so went unnoticed. A review of changed text never showed 18
  new ones.
- **It would have caught**: the two references, if someone had searched for the other ways of writing one.
- **From**: RN-041, RN-070, RN-184, RN-206; conversion 19, sites 1, sites 2; `CHECK_PROVEN_TO_FIRE`.

## 6. Does one run show every failure, the quick ones first?

- **SETTLED BY**: where it stands in the order of its stage, how long it takes beside the one before and the one after, and what still runs
  when it goes red.
- **DEEPER WHEN**: a slower check runs before it, or its red stops others that did not need it to pass. Then move it, or let the others run
  on, and show one run with two faults in it that names both.
- **What happened**: a long check failed three times on small points of text, after about 100 seconds each. Those checks take seconds and now
  run first. Another time a lint failure hid two other checks, which then never ran.
- **It would have caught**: both.
- **From**: RN-065, RN-087, RN-127; conversion 5, verdict 6; `GATE_PREFLIGHT_FIRST`. Answers RN-087.

## 7. Does it run again, or hold, what it has no use for?

- **SETTLED BY**: one line on what makes it run again, and one change that rightly does not. One line on what it holds while it runs, such as
  a build place, a lock or a builder's tree, and whether it is using it all that time.
- **DEEPER WHEN**: it runs again after a change that could not alter its answer, or it holds something shared while it waits or does something
  else. Then time a day's runs and count the ones that could not have come out differently. If it builds code, count the builds too,
  and time a new tree's first run against its second: where the first is much slower, say whether it could start from a copy of a cache
  that another tree holds.
- **What happened**: tests kept a build place for 133 minutes while building nothing. One task of about 1,200 lines ran the tests 19 times.
- **It would have caught**: the build place. The 19 runs only if the count had been looked at.
- **From**: RN-002, RN-015, RN-061, RN-065, RN-080, RN-084, RN-113, RN-123; reversed: cover-one-wide-slot; `CHECKS_RERUN_ONLY_WHAT_CHANGED`.
  Answers RN-084. Answers RN-123.

## 8. Is its limit measured, and would we notice it growing slower?

- **SETTLED BY**: beside each limit in it, where the number was measured and on what day, or the word GUESS. How far the same thing varies when
  nothing has changed. The time of one run today, where that is written down, and what will compare it later: who is told
  when it gets slower, and by which count.
- **DEEPER WHEN**: a limit has no measurement, or what it was measured under has changed; it goes red with nothing changed; or a run now takes
  half as long again as it did (GUESS). Then measure again: the same thing five times unchanged for a limit, or where the added time went.
  For a limit also: what would happen at half of it and at double, how often it stops something and what each stop costs, and whether one
  number fits every case or a usual one with named exceptions does.
- **What happened**: an old limit sent work back over chance differences. A 20% allowance then let the time grow anyway. And one set of tests
  went from 9 to 487 seconds with nothing watching.
- **It would have caught**: the old limit. The 487 seconds only if the comparison is made by a tool, since nobody looks by hand.
- **From**: RN-002, RN-011, RN-017, RN-022, RN-023, RN-024, RN-074, RN-088, RN-090, RN-126, RN-192, RN-193. Answers RN-011. Answers RN-126.
  Answers RN-224. Answers RN-235.

## 9. Does the test need the real thing, and does it always answer the same?

The real thing is a real copy of the project, a real program such as git, the clock, or the network.

- **SETTLED BY**: its time, and one line on what it starts or reads outside itself. If that is nothing, stop.
- **DEEPER WHEN**: it starts a program, reads the clock, waits for a time or takes 100 ms or more. Then say what a test on plain values would
  miss. If nothing, rewrite it so (`TESTS_DECIDE_ON_VALUES`). If something, keep it, and run it several times on a busy machine (`make
  under-load`), with no more copies than show the fault: it slows everyone else's work. A test that failed by chance is always run so,
  before its fix and after.
- **What happened**: 2,969 of 9,507 tests took 96% of the time, mostly by working with real copies of the project.
- **It would have caught**: most of them, one at a time, as each was written.
- **From**: RN-194, RN-195, RN-201; 462 T638. Answers RN-138. Answers RN-194.

## 10. If it breaks or is cut off, can its own fix still land?

- **SETTLED BY**: one sentence for each: what happens to everyone's work if it goes red by mistake, which way its own fix takes to `main`, and
  what a run cut off halfway leaves behind.
- **DEEPER WHEN**: its fix has to pass the check itself, or a run writes something the next one reads. Then try it: a fault put into the check
  and its fix taken through, or a run stopped in the middle and started again.
- **What happened**: a fix waited behind the very check it mended, and main stood still for about two and a half hours. Cutting a background
  build short broke the next build in 29 of 54 tries.
- **It would have caught**: the fix that waited, for certain. The broken builds only by stopping several runs, as one try could have gone well.
- **From**: RN-066, RN-127; reversed: builder-prewarm, unfinished-carry-over. Answers RN-066.

<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.limit_not_raised -->

## 11. If a limit is moved, why was it being passed, and does it still fit what it works with?

A limit is a time, a size or a count at which something stops, waits or goes on. It is also moved when its number stays and its meaning changes.

- **SETTLED BY**: what the thing should take, what it takes, and where the difference goes. Then each setting or limit the limit works with,
  with its value, and one sentence on whether the two still make sense together.
- **DEEPER WHEN**: nobody can say why it takes that long, or two values make no sense side by side. For the first, leave the limit where it is
  and find the cause. For the second, say what each number is for today, and set both from that.
- **What happened**: a check gave up at its 10 seconds 103 times in 13 hours. The first act was to raise the limit to 60, though the git
  command it waits for took 0.012 seconds. And a hook waited 45 seconds for a build that took 68, then ran the old copy it could have run at
  once: the 45 had been set for another purpose, and nobody looked at it again when that changed.
- **It would have caught**: the first. The second only if whoever changed the purpose saw that this moved the limit too.
- **From**: Answers RN-257. Answers RN-025.

# Tried on five past cases

This was done on paper, from the task lines alone, on 2026-12-25. The first two are examples [types.md](types.md) gives of a check. The other
three came from a search of the finished tasks for faults in checks, and no question was written from the first two of them. The second is
where half of question 9 comes from, and one line of question 5 was added after the last, so those two prove little.

| Case | What went wrong | Caught by |
|---|---|---|
| **The retired page that was code** (467 T28) | A check for pointers to retired research pages took the path of a code folder for one, because part of the path matched. It turned promotion red. | **5** |
| **The test that failed on a busy machine** (462 T638) | Starting git failed now and then: 1 of 16 runs, with four copies at once. | **9**, deeper |
| **The stale list of commands** (474 T39) | Whenever a change touched the Makefile, the page made from it went out of date on main, and every session's quick check turned red until someone ran one command. It happened twice in a day. | **4** |
| **The stop that left something behind** (470 T98) | A test that stops a program and looks for leftovers failed once in the lane and passed alone. It cost a red run of 11.4 minutes and a rerun. | **9**, deeper |
| **The citation in backticks** (479 T37) | The lint tool put backticks round a citation in a comment. The check then read the line as citing nothing. | **5**, deeper, and only perhaps |

What the trial shows:

- **All three that count were caught**, two by the cheap look and one only by the deeper one.
- **The retired page** is caught by the second of question 5's two runs, if whoever picks the correct case picks a path that looks like the
  fault.
- **The citation in backticks** was missed at first: it takes someone who thinks of our own tools as writers of the text. Question 5 now names
  them.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long the answers take. That needs real use (S1092).

# What was left out, and where it went

The two collections hold 12 questions under Check and 5 under other types that name Check as well. All 17 are in the list, joined where
two ask nearly the same thing: 3 also asks whether anything waits for the minutes saved, 8 whether the lane has grown slower, and 10
whether a fix can get past its own gate and what a run cut off leaves broken.

Of the 16 asked of every type, five are here: whether the GM has ruled on it and whether we keep undoing it (2), what will show whether it
worked and whether the fault costs us anything (1), and whether a number was ever measured (8). The others, such as "is it what was asked
for?", are not repeated.
