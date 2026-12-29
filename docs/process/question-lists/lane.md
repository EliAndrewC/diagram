# The question list for the lane

Written on 2026-12-25 at the GM's word that the lists not yet in use come first (S1094), in the form of the two he signed off on
2026-12-22, [hooks.md](hooks.md) and [measurements.md](measurements.md). He has not gone through this one. `make task-add` writes its questions
into each new task of the type, and `make decide` and the hand-in ask for the answers (S1090). The trial of the first two lists (S1092) will tune this one as well.

The lane is what happens to finished work between a builder's hand-in and main: carrying it, testing it, sending it back, landing it
([types.md](types.md)). A task is asked the questions its column marks. **New** is a new step or rule of the lane, **changed** a step or
rule that will now do something else, **mended** a fault put right so that a step does what it was meant to, and **standing** a part
that is being looked at again.

Each question has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences
naming what you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. The rules are in
[answering.md](answering.md). A bar marked GUESS has not been measured. No question here asks for another agent.

| # | The question | New | Changed | Mended | Standing |
|---|---|---|---|---|---|
| 1 | Is it what the GM asked for, and has he already ruled on it? | yes | yes | no | no |
| 2 | If it stops, or never finishes, what notices? | yes | yes | no | yes |
| 3 | Can it wait forever on another rule, or on its own fix? | yes | yes | yes | no |
| 4 | When one change is stopped, do the others still land? | yes | yes | no | yes |
| 5 | Does urgent work still get through quickly? | yes | yes | no | yes |
| 6 | Does everything handed over arrive whole, even if a run is cut short? | yes | yes | yes | no |
| 7 | How often is work sent back or rescued by hand, and is the cause built in? | no | yes | yes | yes |
| 8 | Is each check at the right stage, and run again only for what a fix touched? | yes | yes | no | yes |
| 9 | What does it add to the time a change takes to land? | yes | yes | no | yes |
| 10 | What will show whether it works, and when do we look? | yes | yes | no | yes |

The lane's log is `lane.jsonl`, and its list of repairs `repairs.jsonl`, both in `karo-lane/` under the repository's shared git directory.
The lane's own tests, which run its real steps on a small made-up repository, are in `rust/gate/crates/lane_flow/src/flow/tests/`; the
`CLAUDE.md` one folder up says which file tests which step.

<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note -->

# The questions

## 1. Is it what the GM asked for, and has he already ruled on it?

- **SETTLED BY**: his own words, quoted, beside one sentence on what will be built; and one search of his rulings, the reviewer notes and
  the audit register: the words searched for, and what they found.
- **DEEPER WHEN**: the sentence holds a number, a limit or an "only" that his words do not; or the search finds a ruling on it, or
  something like it that was taken back. Then read that entry whole and say what is different now. If nothing is, stop and do not
  build it.
- **What happened**: he agreed that a landing would wait for about six changes. It was built as at most six, and batches averaged 2.4.
- **It would have caught**: that limit, before it was built.
- **From**: RN-001, RN-026, RN-063, RN-206.

## 2. If it stops, or never finishes, what notices?

- **SETTLED BY**: the name of what would wake someone (`make watchdog`, or a line of the lane's log that asks for an action), how long
  that takes, and the test that shows it. For a step that takes in new work, also the point after which it takes in no more. And each
  standing duty that lives inside the part (a restart, a watch, a start, a cleanup): who does it while the part is switched off, and what
  says so.
- **DEEPER WHEN**: nothing would notice; it would take more than an hour (GUESS); or it relies on the session remembering to look. Then
  write down each way it can stop - its program gone, hung, or waiting for a builder who never came - and what notices each. One that
  nothing notices is mended here or filed.
- **What happened**: the lane waited about twelve hours for a repair nobody was making, and the GM found it. Another time a hung test
  held it for almost five. And the scheduler that starts builders was written into validation's runner: with validation held off for a
  day it started nobody, and a session's private script did its work unseen (2026-12-23).
- **It would have caught**: the first two, if it had been asked of the wait for a repair and of the test run; and the scheduler, when it was
  put there.
- **From**: RN-021, RN-026, RN-028, RN-064, RN-188. Answers RN-026. Answers RN-064. Answers RN-135. Answers RN-238. Answers RN-247.

<!-- PROCESS: EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it -->
## 3. Can it wait forever on another rule, or on its own fix?

- **SETTLED BY**: two short lists, what it waits for and what waits for it, with nothing on both; and one sentence on how a fix for this
  very step would land while the step is broken.
- **DEEPER WHEN**: something is on both lists; it waits for a builder, a tree or a repair; or its own fix would have to pass through it.
  Then follow each wait to its end, with every tree taken and every builder busy, and write a test of the ring you find, or name the
  command that breaks it.
- **What happened**: promotion stood still for over an hour on a ring of rules, each sensible alone: a fix needed a tree, and the
  trees were held by work waiting for the fix. Another fix waited behind the very check it mended, for about two and a half hours.
- **It would have caught**: the second, for certain. The ring only if whoever answered went on to the case where every tree is taken.
- **From**: RN-066, RN-200. Answers RN-066. Answers RN-200.

## 4. When one change is stopped, do the others still land?

It may not need to be stopped at all: a small finding can be a task of its own. But a fault already on main is mended first.

- **SETTLED BY**: the name of a lane test in which one of several changes is stopped and the rest go on; and one sentence on what harm is
  done if the change it stops were let through and mended after.
- **DEEPER WHEN**: there is no such test; or the harm is only a matter of wording or tidiness. Then write the test, or let the change
  through and file the finding. Where several fail together, also say how the one at fault is found, and in how many runs.
- **What happened**: one minor finding held back 9 changes, and one refused tick held back 24.
- **It would have caught**: both.
- **From**: RN-073, RN-074, RN-077, RN-097. Answers RN-073. Answers RN-074. Answers RN-097.

## 5. Does urgent work still get through quickly?

- **SETTLED BY**: each queue the change adds or alters, and the line of code or the test that puts urgent work first in it. For a standing
  part, the last urgent change: when it was written, when it landed, and where it waited longest.
- **DEEPER WHEN**: a queue takes things in no order, or in the order they came; or that last one took more than an hour (GUESS). Then
  follow the last three from written to landed, and mend the longest wait. Stop there.
- **What happened**: the fix for the day's worst delay got a builder at once, then waited behind four others at the lane. It took over
  two hours to land. Later the urgent route was found still to run the full 11-minute check.
- **It would have caught**: the wait behind four others, and the full check on the urgent route.
- **From**: RN-030, RN-033, RN-034, RN-035, RN-057, RN-058, RN-097, RN-109, RN-117, RN-156, RN-162, RN-208. Answers RN-030.
  Answers RN-033. Answers RN-034. Answers RN-057. Answers RN-162.

## 6. Does everything handed over arrive whole, even if a run is cut short?

- **SETTLED BY**: the name of a test that stops the step partway and runs it again; and the name of one that hands it more than the usual
  single commit and counts what comes out: commits, files, ticked boxes.
- **DEEPER WHEN**: either test is missing. Then write it. If the step has several points where it could be cut off, stop it at each one
  that has already written something.
- **What happened**: three landings ran over a half-finished copy of a change, and one went out without its code. Cutting a background
  build short broke the next build in 29 of 54 tries.
- **It would have caught**: all of them, had the test been written.
- **From**: RN-127; reversed: builder-prewarm, unfinished-carry-over; the trial below (468 T83).

## 7. How often is work sent back or rescued by hand, and is the cause built in?

- **SETTLED BY**: last week's count of changes landed, sent back, and moved on by hand, from the lane's log and its list of repairs, with
  five of the last two kinds read: what caused each? Before a tool of ours is blamed, one look at whether the cause lay outside, as when
  GitHub or the network is down. For a mended fault, how often that fault is among them, and one search for the same cause elsewhere in
  the lane.
- **DEEPER WHEN**: two of the five have one cause; or more were sent back than landed. Then read 20, or all if fewer, and mend the
  commonest cause, not the single case. If one run hid a second failure behind the first, or two repairs were made where one would
  do, that is such a cause.
- **What happened**: in half a day 15 changes landed and 20 were sent back. A lint failure hid two other checks, which then never ran.
  And on 2026-12-14 three builders hung for over five hours: the network was down.
- **It would have caught**: the half day, on the same day, and the network as the cause of the hung builders. It is a look back, so it
  catches the second case and not the first.
- **From**: RN-021, RN-065, RN-078, RN-079, RN-080, RN-083, RN-087, RN-089, RN-112, RN-114, RN-171. Answers RN-021. Answers RN-141.

## 8. Is each check at the right stage, and run again only for what a fix touched?

- **SETTLED BY**: for each check the change adds, moves or repeats, one sentence on what harm is done if the next stage finds the fault
  instead. "It is found later" is no harm; "it breaks other people's work" is. Then what is run again after a fix, and what in the
  fix could have broken each. A change to a stage is judged by the tasks an hour through the stage that the next task waits for, and
  beside that stands what it spends elsewhere: builders, build places, tokens, and how far `main` falls behind.
- **DEEPER WHEN**: the check is being moved earlier, or a run repeats something the fix could not have broken. Then count how often the
  fault got past the later stage in the last month and what the check costs at each run. With no such count, it stays where it is,
  and the later stage is mended: its red names the change at fault and shows the line, and nothing is run again on a fault already known.
- **What happened**: retesting everything built on one change took 12.6 minutes, and none of that night's seven failures was of the kind
  it looks for.
- **It would have caught**: that retest, and the checks moved earlier again and again because a later stage had found something.
- **From**: RN-036, RN-047, RN-048, RN-051, RN-065, RN-080, RN-090, RN-104, RN-105, RN-106, RN-113, RN-127, RN-157, RN-164, RN-167,
  RN-174, RN-175, RN-210, RN-213; reversed: review-tier. Answers RN-036. Answers RN-127.
  Answers RN-213.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->

## 9. What does it add to the time a change takes to land?

- **SETTLED BY**: the usual time and the slowest tenth of the stage it is in, from last week's lines of the lane's log, beside the same
  two figures a month ago; and what it adds to them. Also anything shared that it holds, such as a tree or a place to build, and
  whether it is using it all that time. A new one that reads logs or transcripts also says what it should
  take, worked out from what it must read, keep and print, and how many times above that its first version stands
  (question 11 of `measurements.md`). And who is told when the stage gets slower, by which count: `make watchdog` flags a run past three
  times the usual, or five minutes of crates compiled twice, and `slow-run.md` is what is asked of it.
- **DEEPER WHEN**: the time has grown by a fifth (GUESS) in the month; the change adds more than a minute (GUESS); or it holds something
  while only waiting. Then read the five slowest runs step by step, and name the step that grew.
- **What happened**: landings went from a few minutes to as many as 36 and nobody noticed. Later promotion had grown to 20 to 40 minutes,
  with nothing watching it either.
- **It would have caught**: both, months of small additions at a time, if any lane task had been asked it on the way.
- **From**: RN-022, RN-023, RN-024, RN-061, RN-074, RN-084, RN-090, RN-192, RN-193; reversed: cover-one-wide-slot. Answers RN-074.

## 10. What will show whether it works, and when do we look?

- **SETTLED BY**: its entry in the audit register: the figure as it is today, the figure that would mean "take it out", and the date
  someone looks. For a standing part, what was found the last time, and how often it has caught anything.
- **DEEPER WHEN**: that date has passed; nobody has ever looked; or it has never caught anything. Then take the figure again with the
  entry's own command, and judge it on what it costs. If it has no command, that is a task of its own and is filed.
- **What happened**: when the GM went back to check, some safeguards had caught nothing and slowed everything.
- **It would have caught**: those safeguards, at the first date set for them.
- **From**: RN-001, RN-002, RN-009, RN-013, RN-015, RN-020, RN-029, RN-032, RN-136. Answers RN-032.

# Tried on five past cases

This was done on paper, from the records, on 2026-12-25. All five are times the lane went wrong. The first two are where questions 2 and
3 come from, so they prove little. The next two are examples [types.md](types.md) gives of lane work, and the last was found in the
closed tasks. No collected question was written from those three.

| Case | What went wrong | Caught by |
|---|---|---|
| **The twelve-hour wait** (2026-11-30) | A batch waited for a repair nobody was making. The session is woken by lines in the lane's log, and none was written. | **2** |
| **The ring of rules** (2026-12-16) | A fix needed a tree, and the trees were held by work waiting for that fix. | **3**, by its deeper look |
| **The lost commit** (468 T83) | A hand-in took only the last commit of a tree that held two, and the one under it was lost. | **6** |
| **The task list in conflict** (468 T174) | Two finished repairs, on one day, could not be joined to the shared branch, as each had changed a task list that others had changed too. Both were left to be carried by hand. | **7**, at the second one |
| **The same test ten times** (477 T500) | Promotion tested up to a certain change and no further. That stretch failed, and the fix lay just behind it. So it ran the same failing stretch ten times, at about ten minutes each. | **3** |

What the trial shows:

- **All five were caught, but of the three that count only one was caught cleanly**: the same test run ten times. One sentence on how a
  fix would get in past a failing stretch would have shown that it could not.
- **The lost commit showed a gap.** The collected question asks only what is left broken when a step is stopped halfway, and this hand-in
  was not stopped. Question 6 now also asks for a test with more than one commit. That was written with this case in mind.
- **The task list in conflict** is caught late. Nothing here would have foreseen it.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long the answers take. That needs real use.

# What was left out, and where it went

The two collections hold 13 questions under Lane and 11 under other types that name Lane as well. Of these 24, 21 are in the list, joined
where they ask nearly the same thing. Three are not:

- **What still uses the old place or the old arrangement?** A task that moves something is a Move as well, and is asked it there.
- **Is the limit on the thing that really runs out?** This is about setting a limit, and stands under Task handling.
- **Would trying it both ways at random settle it?** This is about how to measure, and stands under Measurement.

Of the 16 questions asked of every type, questions 1 and 10 carry three, and question 2 part of a fourth (does it rely on the session
remembering?). The others, such as "what do others already do?", are not repeated here.
