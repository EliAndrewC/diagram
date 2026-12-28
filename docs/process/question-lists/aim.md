# The three questions every task is asked first

Look here when you answer the Aim list, the first in each task's file, or judge its answers in a plan review.

The GM asked for them on 2026-12-25 (S1783), after S1780 was filed to have the watchdog hold real findings back for 30 minutes because the
session was woken too often. He has not read this page. `make task-add` writes the three into every task it attaches a question list to,
once, ahead of the lists of its types; `make decide` refuses the task until they are answered, and the plan review rules on each by name. Where
a section says `**Small change.**`, for a change under 100 code lines, no review runs, and the builder answers the three in one paragraph,
`**Aims.** (1) ... (2) ... (3) ...`, and no other list (S1836, S1912) but a speed-up's sum in one line (S2303) and the six questions on a
process change where its task names a rule (529 T05). A change under ten without that line writes no answers: the review
rules on the three from its line and its diff (S1839).
The rules for an answer are in [answering.md](answering.md).

| # | The question | Any work |
|---|---|---|
| 1 | If this began with a complaint of too much or too little, is the complaint right? | yes |
| 2 | Is the thing we count, speed up or soften itself right, and why is there so much of it? | yes |
| 3 | Does the change take the cause away, or leave it broken and hide it? | yes |

# The questions

## 1. If this began with a complaint of too much or too little, is the complaint right?

Too slow, too many, too chatty, too rare: whoever made it, the GM too. Something plainly broken, or a thing he asked to have, is no such
complaint: say which it is, name what shows it, and go on.

- **SETTLED BY**: the figure now, beside the figure before it was complained of and beside what is needed, each with the log, command or
  file it comes from.
- **DEEPER WHEN**: there is no figure from before, or the figures do not bear the complaint out. For the first, work out what is needed
  and compare with that. For the second, stop, and tell whoever complained what was measured.
- **What happened**: the GM, 2026-12-25, 7:27 PM ET: "we should ask 'is the current level of chattiness actually correct? Eli thinks it
  isn't ... and seems chattier than it needs to be, but is he just wrong?' (I don't think I am wrong but I might be! Don't presume my
  complaints are valid when they are about something like 'this seems too chatty'.)"

<!-- PROCESS: GM_ESCALATIONS_FILTERED.correction_names_question -->
## 2. Is the thing we count, speed up or soften itself right, and why is there so much of it?

"The GM ruled it" does not end this question. Where a ruling of his is the reason for a step, whatever the work is about: do his words, and
the reason he gave for them, cover this case?

- **SETTLED BY**: the count or the time split by what causes it, the largest cause named with where it was read, and one sentence on
  whether that cause should be there at all. Where the work is about no amount, say so and name what it is about. Where a step rests on a
  ruling of his, also his words and his reason, quoted with where they stand, and one sentence on whether both cover this case.
- **DEEPER WHEN**: the largest cause should not be there, or nobody can say why it is. Then the task is that cause: find it before
  anything is built on the number. Or his words or his reason do not plainly cover this case. Then the ruling stands where it does, and
  this case is open: look at what his reason rests on, a measurement say, for this case, and put to him what you found, as a question. Do
  not drop the step on your own reading.
- **What happened**: the GM, 2026-12-25, 7:23 PM ET: "In this case a good question would look something like 'If we were woken 19 times by
  background jobs or helpers finishing, then is that the rigfht number? Are we running too much stuff ourselves?'" About 40 of the 56
  that ended that evening were the coordinating session's own commands, work it should have handed out (S1783's file).
  And on a ruling, 2026-12-25, 11:28 PM ET, when plan reviews were kept for a very small change because he had ruled that they stay:
  "It wasn't "literally every change should get a plan review", it was that we were keeping it because the measurements support it. Do
  they actually make sense for a change this small? Maybe! Maybe not." (row 5 of `make question-misses`, S2115)

<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.load_kept_until_mended -->
## 3. Does the change take the cause away, or leave it broken and hide it?

Hiding is a message silenced or put off, a limit raised, a retry, a check that goes on unanswered, a wait added, load lowered so that the
fault does not show.

- **SETTLED BY**: the cause, with the line, log or measurement that shows it, and which part of the change takes it away. Where nothing is
  broken, say so and name what the change adds or records. For a fault that load brought out, also the reading, under that load and not
  at rest, that will show the fix holds.
- **DEEPER WHEN**: the change does one of the things above, or no part of it reaches the cause. Then stop: this is no longer the task.
  Turn the task to the cause, its title too. Something that hides may stand beside the mend of the cause, never in its place, and the
  answer says what ends it.
- **What happened**: the GM, 2026-12-25, 7:19 PM ET: "Does our checklist-based apporach really allow "leave things broken but make a
  change that masks the brokenness"?! If so then that needs to be a question!"

# Tried on five past cases

On paper, from the task lines and the GM's words, on 2026-12-25. The questions were written from the first case, so it proves little.

| Case | What was proposed | What the questions say |
|---|---|---|
| **The session woken too often** (S1780 as filed at 7:08 PM ET, commit 4994ac6d75) | hold the watchdog's lines and wake once in 30 minutes | **2** and **3** stop it: 19 of its 44 wakes were ends of the session's own jobs, and the lines held back are real findings. It was turned to handing the work out (4674a352cc) |
| **The check that gave up at 10 seconds** (RN-257) | raise the limit to 60 | **3** stops it: the git command it waits for took 0.012 seconds, so the cause was our own code |
| **The limits lowered after a crash** (RN-255) | run less, so that the bug does not trigger | **3** stops it: load lowered is on its list |
| **The conflict check that went unanswered** (S8) | find why it is slow and mend it, the limit kept | all three let it pass: 7 refusals in 6 hours are counted, the slow steps are timed, and the cause is what is mended |
| **A quick count of a cost asked one question more** (S1546) | a new question in a list | all three let it pass: no complaint of degree, no amount, and nothing broken is covered up |

Three are stopped and two pass, as they should. The trial does not show whether someone in a hurry answers honestly: the plan review is
there for that. What would show the questions are not working is a task the GM says hides a fault, though its Aim list was answered.

# Why one page, and not a row in each list

A task of three types would answer the same three questions three times, eight pages would hold copies that drift apart, and a list written
later could leave them out. A small change to a hook is asked them too, though it answers little else of its list.
