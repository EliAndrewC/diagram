# The question list for a speed-up
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered -->

Load this file when: your task's type is Speed-up, or you judge someone's answers for one.

Written on 2026-12-25 (S1100) from the questions the GM signed off on 2026-12-22, in the form of the Hook list. He has not read this
page. `make task-add` writes its questions into each new task of the type Speed-up, and into any it is given `PERF=1` for (S1528), read
from this page, and `make decide` and the hand-in ask for the answers (S1090). The trial of the first lists (S1092) will tune it.
It was tried on five past cases: [speed-ups-tried.md](speed-ups-tried.md).

A speed-up is work that leaves the outcome as it was and changes only the time or the memory it takes
([types.md](types.md)); fewer tokens are [token-efficiency.md](token-efficiency.md)'s. There are ten questions, and two more for map work. The first five, and 12, are asked before the work starts,
because the answer may be not to do it: if 1 says it can be avoided, or 2 that nothing waits for it and nothing else is saved, stop there.
Question 12 came last (S1546), and the others kept their numbers, since tasks already filed hold them.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. The rules are in [answering.md](answering.md). A bar
marked GUESS has not been measured.

| # | The question | When | Other work | Map work |
|---|---|---|---|---|
| 1 | Is this what holds everything up now, and can it be avoided? | before | yes | yes |
| 2 | Does anything wait for the minutes it saves? | before | yes | yes |
| 3 | Has the slow step been taken apart before a cause is named? | before | yes | yes |
| 4 | Has this been done already, tried, or ruled on? | before | yes | yes |
| 5 | What should it save, how often, and is that worth its cost? | before | yes | yes |
| 6 | Does it remove work, or only move it? | both | yes | yes |
| 7 | What does the faster way give up? | both | yes | yes |
| 8 | Did the whole get faster? | after | yes | yes |
| 9 | What was decided, and where is it written? | after | yes | yes |
| 10 | How does the work grow with the settlement? | both | no | yes |
| 11 | Did any map move, and does it still keep the research? | both | no | yes |
| 12 | What should the work take, and how far from that is it? | both | yes | yes |

**Work of two types is not asked the same thing twice.** One answer serves both lists: question 1 here is question 1 of
[hooks.md](hooks.md) for a hook made faster, and questions 8 and 12 here are 6 and 8, and 11, of [measurements.md](measurements.md). A task
whose types name both Map and Speed-up is map work, and answers two more, 10 and 11; any other answers the rest.

# The questions

## 1. Is this what holds everything up now, and can it be avoided?

- **SETTLED BY**: the whole it is part of (a task, a landing, a turn), how long that takes, and this step's share of it, from a report
  or a log you name. Then one sentence on what would go wrong if the step were not done at all, and one on another way to the same
  outcome: one that does without the slow tool altogether (no git call, no new process, no whole file read), or that asks once for all
  and not once for each file. Where the whole is a run or a task, list its every step first, the time no step names as one of them, each
  with whether it is needed and what it should take. The step to work on is the one furthest above, in minutes, not the one you were sent to.
- **DEEPER WHEN**: another step takes more of the same whole, nothing would go wrong without this one, or there is such another way.
  Then say why this step comes first, make the task its removal, or take the other way or say what rules it out.
- **What happened**: the session named the fixed cost of a task as the main problem. It was 11 to 16% of the time.
- **It would have caught**: that claim, when it was made.
- **From**: RN-021, RN-023, RN-042, RN-044, RN-046, RN-121, RN-140, RN-212, RN-217; the performance checklist's first question.
  Answers RN-121. Answers RN-217.

<!-- PROCESS: GATE_TIME_ATTRIBUTED.blocking_told_apart -->

## 2. Does anything wait for the minutes it saves?

- **SETTLED BY**: beside each figure, one of three: the work waits on it, it runs beside the work, or that was not measured. `make
  task-time` tells the first two apart for a task. The kinds are never added together. Where work waits, also what it needs from this
  step, and whether the step could start sooner or run beside it.
- **DEEPER WHEN**: it runs beside the work, or was not measured. Then name what else it saves (memory, processor time, tokens) and how
  much. If it saves none of these, the work is not done. Or it could start sooner or run beside: weigh that first, by question 7.
- **What happened**: plan reviews were said to cost 10 to 14 hours a day, in one figure that did not say what waited. Most of it was two
  commands and not the reviews. A builder sat waiting for a review about a minute each time. And until the GM asked, on 2026-11-25,
  builders waited out each plan review before they began.
- **It would have caught**: that figure, before a change was proposed on it; and that wait.
- **From**: RN-036, RN-037, RN-040, RN-090, RN-122, RN-243; the performance checklist's first question. Answers RN-122. Answers RN-124.
  Answers RN-243.

## 3. Has the slow step been taken apart before a cause is named?

- **SETTLED BY**: the step run once alone, its time beside its time in ordinary use, and its parts: how much is work, how much is
  waiting for a turn, and how many times it runs. The largest part is the cause you name.
- **DEEPER WHEN**: most of it is waiting, or it runs more often than its input changes. If it waits, find what it waits behind, and
  whether quick jobs stand behind slow ones. If it runs too often, find what sets it off. Look no further than that one part.
- **What happened**: tests were blamed for being slow. Alone they took one to three seconds. The rest was mostly a build waiting up
  to 57 seconds for its turn.
- **It would have caught**: the wrong cause, with one run.
- **From**: RN-002, RN-015, RN-123, RN-132, RN-169, RN-202, RN-207, RN-208. Answers RN-121. Answers RN-132.

## 4. Has this been done already, tried, or ruled on?

- **SETTLED BY**: `make settled ASK="<words>"`: its word, what has moved since, and whether another answer would change what we do. Then one search of the GM's rulings, the reviewer notes and `docs/process/audits/` (the options turned down are its
  `declined-*.md` files): the words searched for and what they found. One sentence on whether something already produces this result,
  and one on how the tool or the language itself offers to do it.
- **DEEPER WHEN**: the search finds the same idea, turned down or taken back. Then read that entry whole, its `falsifier` line first,
  and say what is different now. If nothing is, stop.
- **What happened**: the full check compiled everything three times and ran the tests twice. And a limit on compilers was made by
  hand, when the build tool has a shared one of its own.
- **It would have caught**: both, if the search was made.
- **From**: RN-010, RN-012, RN-027, RN-029, RN-063, RN-077, RN-123, RN-206, RN-207. Answers RN-012. Answers RN-123. Answers RN-206.
  Answers RN-207.

## 5. What should it save, how often, and is that worth its cost?

- **SETTLED BY**: three numbers written down before the work: the time saved each time, how many times a day it would apply, counted
  over a recent ordinary day, and what the work costs to build and keep. Each says measured or guess. Where it will be timed, also the
  smallest saving that would matter, and how many runs show it against the times' known scatter (`make how-sure`).
  Where the GM said how it is to work, also his words, quoted and laid out as parts, each with the count that will show that part at work.
  <!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.three_times_weighed -->
  And three times: busy, quiet ([quiet-times.md](../quiet-times.md)) and what it should take (12), of the part changed, not of the whole
  step. Say which gap the saving draws on, for it is no larger: **busy less quiet**, saved by less load, or **quiet less should**, by a better
  step (on a busy day, times busy over quiet).
- **DEEPER WHEN**: no quiet time: see that page. Or it would apply to fewer than one case in ten (GUESS)
  or save under a second each time (GUESS), or the count comes
  from a quiet day. Then count a busy day as well. A small saving is not turned down for its size alone: weigh it against its cost,
  and if it is not taken, list it with its figure (question 9).
- **What happened**: one idea would have helped 3 more of 258 cases. Five others saved under a second a run. And 7.0 s at a
  load of 48 fell to 2.2 at 20, where the old build fell by a third (S1768).
- **It would have caught**: all seven.
- **From**: RN-021, RN-046, RN-179, RN-181, RN-216; declined: pool-idle-ranking-parts, test-run-levers, staging-commit-fold; the
  performance checklist's third question. Answers RN-216.

## 6. Does it remove work, or only move it?

Work is removed when fewer things are tried, a result is kept, or a cheap test comes before a dear one. It is moved when it is done by
another step, at another time, or under another name.

- **SETTLED BY**: one sentence naming the work that is no longer done. Then what else uses the thing you changed, by one search, and
  whether each of those now does more. For Rust code, what else uses it is the crates built on each crate changed, and on each that takes a new
  dependency or is one: `make crate-users CRATE="<directory> ..."` counts them, and all compile again at its every edit.
- **DEEPER WHEN**: you cannot name any work that is gone, or something else does more. Then time that other step before and after too,
  and count both in the saving. Work put off until later is counted with the mending it brings. Or 50 crates or more are built on it (S2393). Then a
  new dependency goes to the tests or programs that use it, never to a library under the others; and an edit is made where fewer build on
  it, or what one landing makes others compile (1 to 86 minutes) is set against question 5's saving.
- **What happened**: a stage of the map engine made 38 to 44% fewer calls, and took 0 to 6% less time. Much of the work had only been
  written out in place. And two speed-ups to save 3 minutes a day (S2314, S2346) edited a crate that 95 of 97 are built on, about 28 minutes a landing.
- **It would have caught**: the first, had anyone tried to name the work that was gone; and those two.
- **From**: RN-009, RN-015, RN-090; the performance checklist's second question.

## 7. What does the faster way give up?

- **SETTLED BY**: one line on what is now done less, later or not at all, and what would show if that mattered. For a result that is
  kept and used again: everything it depends on, and which of those would not be noticed if it changed. For work started early: how
  often it would be thrown away; what it shares with the work it runs beside (a cache, a tree, a build place); and what it leaves broken
  there if it is cut short. For a cheaper model or a shorter text: one past case that the old way got right, tried the new way.
- **DEEPER WHEN**: a kept result depends on something that would not be noticed, or the early work would be thrown away more than one
  time in ten (GUESS). For the first, write a test in which that thing changes, or do not keep the result. For the second, set the
  minutes thrown away against those saved.
- **What happened**: building before a review came back was worth it, as 5 of 69 blocked reviews undid any work. Starting a fix before
  the fault was shown was not: the first idea of the fault was wrong in 8 of 42. A cheaper model took 2.7 times as long and cut a
  question the GM had answered.
- **It would have caught**: the second and the third, which were measured and not taken up.
- **From**: RN-006, RN-007, RN-082, RN-124; declined: split-reproduction, escalation-sonnet. Answers RN-082. Answers RN-124.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.small_change_counted, TIME_THE_GOAL_COUNT_THE_GATE.shortfall_told_apart, TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out -->

## 8. Did the whole get faster?

- **SETTLED BY**: one of two. **A small change is counted, not timed**: under ten lines of code (the larger of those added and those
  taken out; tests, comments and blank lines apart), where a count on the old code and the new, by its own test or a counter, shows whole
  pieces of work gone (programs started, files read, listings, builds) and question 6 found nothing that does more. Give the two counts and
  write `not timed`: no old program is built or run against the new, and what question 5 expected stays a guess. **Any other change is
  timed**: the whole from question 1, before and after, beside what question 5 expected. For each side: the size of the work and how much
  else was running. Then the word of `make how-sure` on the two lists of times (`LESS=1`); CANNOT TELL is never written as no
  difference. Run old and new by turns where you can, and the old one twice, to see how much it varies by itself.
  **No trial is waited out**: none is made where a replay or a count has already decided whether the change stays. For any other, run each side
  once and multiply. No program is built at another `opt-level` for a trial: count
  its instructions, old and new, on the builds there are (`make callgrind`), or run the debug build of both sides.
  Past 10 minutes of waiting (GUESS) on all of the task's trials, over all its builders, their builds, processor seconds and callgrind runs too, or where only clock time would tell and the load (`/proc/loadavg`) is above the
  cores (`nproc`), leave it: write `not timed: <the load, or the minutes>` and give the figure to the change's `looks` trigger or to a task of its own.
- **DEEPER WHEN**: the step got faster and the whole did not, the gain is no larger than the old way's own variation, or less came than
  question 5 expected. Then find what the time went to, in this order. First each part of what was asked for, against the words: one never
  built is built, or filed. Then each part's count: one built and not at work is a bug, mended or filed. Only with both whole was the
  estimate wrong: that is fine, and is accepted in writing (question 9). If none of this can be told, say the gain was not shown. A timing
  is evidence and never refuses a landing. A small change is timed after all where no count falls, as when the same work is run side by
  side, where the count is of calls inside one program, or where someone is to be told the seconds it saved. Where the figure meant to
  move did not, or another did, the figure itself may be wrong: read three of the things it counts, and look for the gain under another
  name.
- **What happened**: after several fixes a batch still took 48 minutes. The repair builder was the slow part, and the fixes were to the
  re-run. And a change of nine lines (S1728) was done in about 25 minutes, its test having counted 12 listings and 12 reads fall to 1 and
  6. An hour more went to running the whole program old and new, which changed nothing (S1831). And with the shared compile cache (S1527)
  each builder was to recompile only what it changed. It served 1.1%, by a bug, then about a third. It was asked only whether that beat
  the 19% where it pays, never why it was not near all: nothing put the current libraries in, and only a task's first build read it. And a
  report's "compiles" left out those of the lint (451 T522), so a faster compiler could have shown as faster lint. And two builders waited
  34 and 37 minutes on their own trials at a load of 45 to 98 on 22 cores (S2237, S2265); a replay had decided the first already.
- **It would have caught**: the first of those fixes, and so the choice of the next; the hour; the two trials; the cache's two missing parts; and that
  report.
- **From**: RN-005, RN-009, RN-090, RN-108, RN-147, RN-150, RN-153, RN-165, RN-206; declined: rust-compile-levers, build-levers; the
  performance checklist's fifth question. Answers RN-008. Answers RN-009. Answers RN-206.

<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.declined_recorded, DECISION_RECORDED_WHERE_MADE.same_landing -->

## 9. What was decided, and where is it written?

- **SETTLED BY**: the entry, by its path: a process decision's `history.md` or a page of `docs/process/audits/`. It holds the
  figures, what was turned down, what would change our mind, and the date someone looks again. And who is told if the thing gets
  slower again, by which count.
- **DEEPER WHEN**: something measured was not taken. Then it has an entry too, with its figure, however small the saving.
- **What happened**: on 2026-11-26, 254 of the 267 things in force had no record of whether they worked. The GM also says that 3% here
  and 3% there add up, and that a report ranked by size drops them.
- **It would have caught**: little by itself. It is what lets question 4 find anything.
- **From**: RN-001, RN-002, RN-013, RN-015, RN-020, RN-029, RN-136, RN-216; the performance checklist's seventh question. Answers RN-136.
  Answers RN-216.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->

## 12. What should the work take, and how far from that is it?

- **SETTLED BY**: before, the processor seconds it should take, as a sum: each thing it must read, start, compute or write, with its size or
  count beside it and its rate; its memory likewise. It is no answer where a thing has no size, where the figure is another's (a title's, the
  GM's, another task's) without its sum, or where it is what the work takes now. After, for each, `<n> times above` (what it takes now, divided by what it should),
  and what accounts for the rest. A rest nobody can explain is written `not accounted for`.
  A small change writes it in one line of its section: `**Should take.** <each thing, with its size or count and its rate, and the sum in
  processor seconds>; <n> times above`. One counted and not timed (question 8) gives both from its count: the pieces done now, divided by those needed.
- **DEEPER WHEN**: it stands ten times or more above, or a rest is not accounted for. Then it is not finished. Go on, or hand it in as a
  part and write `goes on in <id>`, the task that takes the rest, filed before the hand-in. The hand-in refuses it with neither.
- **What happened**: a check whose git command takes 0.012 seconds was to come under 2 (RN-258). And a report's memory was to come
  under 300 MB, a guess, where about 40 should do (S128, S1543). And S2202 wrote "about 1 s" with no size, and its reviewer passed it; the
  sum gives 0.4.
- **It would have caught**: the three aims, before the work.
- **From**: RN-258; the hand-edit checklist's first question. Answers RN-258.

# Two more, for map work alone

A task that is both Map and Speed-up answers these as well. None of the 11 speed tasks that answered that checklist from 2026-12-01 to 2026-12-19
was map work, so nobody else is asked them.

## 10. How does the work grow with the settlement?

- **SETTLED BY**: the stage's growth from 10 to 80 households, as `make work-budget` prints it, before and after.
- **DEEPER WHEN**: the work grows faster than what is placed. Then say whether this change bends that curve, and if not, what would.

## 11. Did any map move, and does it still keep the research?

- **SETTLED BY**: which maps moved, and the checks of the rules and the research claims, green on them. A map may move; it is held to
  the rules and the research, never to identical output.
- **DEEPER WHEN**: a check is red, or a moved map has no check for what moved. Then that is mended before any time is claimed.
