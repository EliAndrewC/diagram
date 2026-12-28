# The question list for a hook

The GM signed this list off on 2026-12-22 (495 T43), its tenth question and the lighter way for a small change with it. `make
task-add` writes its questions into each new task of the type Hook (S1089), read from this page; `make decide` and the hand-in ask for the answers (S1090).

A hook is a rule that steps in by itself while a session or a builder is working ([types.md](types.md)). These ten questions are for
a **new** hook, a **changed** one, and a **standing** one that is being looked at again. They go in order: if the first answer is
"not needed", the hook is removed and the rest are not asked.

Each has two lines. **SETTLED BY** is the cheap look that answers it in the common case: do that, write one or two sentences naming what
you saw, and go on. **DEEPER WHEN** says what sends you further, and how far. "Yes" or "no" alone is not an answer, and neither is a
review nobody asked for. The rules are in [answering.md](answering.md). A bar marked GUESS has not been measured.

| # | The question | New | Changed | Standing |
|---|---|---|---|---|
| 1 | Is it needed at all? | yes | yes | yes |
| 2 | Is a hook the best way to do it? | yes | yes | yes |
| 3 | Have we tried this before, or has the GM ruled on it? | yes | yes | no |
| 4 | What does it cost on an ordinary day? | yes | yes | yes |
| 5 | How often does it step in, and was it needed each time? | yes | yes | yes |
| 6 | Can whoever it stops do what it asks, and does one answer clear it? | yes | yes | yes |
| 7 | If it breaks, can everyone still work, and how does the fix reach them? | yes | yes | no |
| 8 | Having fixed the fault we were shown, did we look for others like it? | no | yes | no |
| 9 | What will show whether it works, and when do we look? | yes | yes | yes |
| 10 | Does it leave correct work alone? | yes | yes | yes |

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_work_asked_less -->
**A small change to a hook** answers question 1 and the questions the change touches, not the whole column. It names the ones it
touches: a change to how the hook recognizes a command, for instance, touches 10.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.new_guard_asked_two -->
A change whose section says `**Small change.**` answers none of this list, with one exception: where it makes a hook, or gives one a
refusal it did not have, it answers 4 and 6, in a line of its own, `**Guard.** (4) ... (6) ...`.

<!-- PROCESS: GUARD_FIRINGS_LOGGED.refusals_budgeted -->
**A standing hook is looked at** once it refuses more than 10 times a day over a week (GUESS), the one that refuses most first.

# The questions

## 1. Is it needed at all?

What would go wrong without it? Can that still happen? Does something else already catch it? Ask this of each step inside the hook
too, and before any work to make it faster.

- **SETTLED BY**: the live process decision the hook enforces, by name, and one line from a quick look at its code saying that it
  does what the decision says. That is a yes. A step inside the hook is asked the same: which rule does it serve?
- **DEEPER WHEN**: no live decision names it; something else is known to watch for the same thing; or the task is to make it
  faster or cheaper. Then find the failure it was built for, with its date, what has changed since, and everything that now
  watches for it. For a standing hook, also read its last 30 days of firings (`make guard-log GUARD=<name> SINCE=<date>`) and what
  each led to. Stop there.
- **What happened**: the session was asked at dozens of turns in one day whether work was scheduled, after three other things had
  begun to watch for that.
- **It would have caught**: that hook, when the first of the three others arrived.
- **From**: RN-140, RN-198, RN-212, RN-217; the GM's "still serving its purpose". Answers RN-140. Answers RN-198. Answers RN-217.

## 2. Is a hook the best way to do it?

Could a clearer instruction do, or a tool that does the work itself? Could it run once, or somewhere else, and not every time?

- **SETTLED BY**: the reason for a hook in the decision's own `why.md` or `history.md`, and one sentence saying whether you agree
  and why.
- **DEEPER WHEN**: the decision gives no reason, you do not agree with it, or the hook asks a person for something a program could
  do. Then write down each other way, with the reason it was not taken. "Nobody considered it" is an answer, and means go back. No
  code is read for this.
- **What happened**: for two weeks a hook stopped the session to make it hand out the next task. Then the program that runs the lane
  was set to hand out the listed tasks itself.
- **It would have caught**: the stops themselves. They were asking a person for something a program could do.
- **From**: RN-086, RN-087, RN-091, RN-098, RN-190, RN-217; the GM's "a better way to do it". Answers RN-091. Answers RN-217.

## 3. Have we tried this before, or has the GM ruled on it?

- **SETTLED BY**: one search of his rulings, the reviewer notes and the audit register: the words searched for, and what they
  found.
- **DEEPER WHEN**: the search finds something like it that was taken back, or a ruling on it. Then read that entry whole and say
  what is different now. If nothing is, stop and do not build it.
- **What happened**: a hook that stopped the session to keep it busy was retired. One like it was back three days later.
- **It would have caught**: the second hook, before it was built.
- **From**: RN-010, RN-029, RN-063; reversed: pool-idle-queue.

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->

## 4. What does it cost on an ordinary day?

Count seconds, extra turns and tokens, on the days when nothing is wrong. Those are nearly all days.

- **SETTLED BY**: the usual time, the slowest tenth and the slowest of all, and the length of its message times how often it
  appears. `~/.claude/guard-log/stop-timing.tsv` has the times of every hook that runs when a session stops, and of the others
  only when they take over a second. For those, time a few runs by hand. A new one that reads logs or transcripts also says what it should
  take, worked out from what it must read, keep and print, and how many times above that its first version stands
  (question 11 of `measurements.md`).
- **DEEPER WHEN**: it runs at every message, command or stop and its slowest run is over a second (GUESS); or it starts a build or
  waits for something. Then time it while the machine is busy, and count the extra turns it causes in an hour.
- **What happened**: the usual wait each time the session stopped went from 0.13 to 10.2 seconds in a month.
- **It would have caught**: each addition to that wait as it was made, and not the sum of them a month later.
- **From**: RN-085, RN-086, RN-134, RN-146, RN-196; the GM's "how long it takes". Answers RN-085. Answers RN-086. Answers RN-134.

## 5. How often does it step in, and was it needed each time?

A hook is the safety net, not the normal way the work gets done. A stop is needed only if it asks for a decision that this session
alone can make.

- **SETTLED BY**: how many times it stepped in last week and how often its way round was used (`make guard-log`), with five of the
  firings read: what did each change? Also how often it stopped the same thing more than once in one session. For a new hook, how often it
  would have fired over last week's work.
- **DEEPER WHEN**: it steps in more than ten times a day (GUESS), its way round is used for more than one firing in ten (GUESS),
  or one of the five asked for no decision. Then read 20 of them, or all if fewer.
- **What happened**: 37 turns were forced in one morning, and about 14 of them needed no decision. The idle-builder hook later
  stopped most of the session's turns for two days.
- **It would have caught**: both, from the first day's log.
- **From**: RN-001, RN-009, RN-028, RN-032, RN-070, RN-091; reversed: plan-gate-escape, check-tier-checks. Answers RN-070. Answers RN-086.
  Answers RN-091. Answers RN-128. Answers RN-198.

## 6. Can whoever it stops do what it asks, and does one answer clear it?

- **SETTLED BY**: the name of a test for each state in which the answer is impossible: every builder busy, memory short, the lane
  held, or something else waiting for this very answer. The name of a test that the same thing, also when put in other words, is
  not refused again once it is answered. The line of its message that says how to get past it when it is wrong.
- **DEEPER WHEN**: a state has no test. Then write that test before the hook goes into use. There is nothing further to look at.
- **What happened**: with every builder busy, the idle-builder hook asked for a task to be handed out. Once told why not, it asked
  about the next task.
- **It would have caught**: that hook, before it was in use. Nobody had tried it with every builder busy.
- **From**: RN-085, RN-086, RN-200; reversed: lane-hold; sites 3; conversions 12 to 14. Answers RN-085. Answers RN-086.

## 7. If it breaks, can everyone still work, and how does the fix reach them?

Breaking includes being too slow and being cut off. "Still work" includes still being protected.

- **SETTLED BY**: its time limit beside the longest thing it waits for, one sentence on what happens when it crashes or is cut
  off, and which copy of it sessions run.
- **DEEPER WHEN**: it waits for a build, it protects work from being lost, or it or a check it feeds could hold up its own fix.
  Then try each one: a crash, the time limit, a program that is out of date; and say how long a fix takes to arrive. Only where it
  protects work from being lost, one agent that did not write it is asked one thing: how could this fail and leave us unprotected?
- **What happened**: a hook waited 45 seconds for a build that took over 60, then used the old build anyway. Another time three
  fixes to hooks waited over two and a half hours, because sessions ran main's copy and main was standing still.
- **It would have caught**: the 45-second wait, for certain. It would have shown the three fixes' delay was possible, not prevented it.
- **From**: RN-025, RN-066, RN-101, RN-116, RN-183. Answers RN-025. Answers RN-066.

## 8. Having fixed the fault we were shown, did we look for others like it?

- **SETTLED BY**: the cause in one sentence, one search for the same cause in this hook and the others, and what it found, each
  thing fixed or filed.
- **DEEPER WHEN**: the same fault has been fixed before, or a search for words cannot find its cause. Then read the code of the
  hooks that do the same kind of thing, not of all of them, and let the test cover the whole class.
- **What happened**: the GM had to point out wasteful hook messages three times. Each time, the ones he named were fixed and others
  were left for him to find.
- **It would have caught**: the second and third times.
- **From**: RN-070. Answers RN-070.

## 9. What will show whether it works, and when do we look?

- **SETTLED BY**: its entry in the audit register: the figure as it is today, the figure that would mean "take it out", and the
  date someone looks. For a standing hook, what was found the last time.
- **DEEPER WHEN**: that date has passed, or nobody has ever looked. Then take the figure again with the entry's own command. If it
  has none, that is a task of its own and is filed.
- **What happened**: a hook was built to ask for a written handover and a restart. The GM chose another way that same week. In 17
  later chances it did not fire, and it was retired within a week of being built.
- **It would have caught**: little there, as that hook was looked at soon. But on 2026-11-26, 254 of the 267 things in force had no
  record of whether they worked.
- **From**: RN-001, RN-002, RN-013, RN-015, RN-020, RN-029, RN-136; reversed: coordinator-handover.

## 10. Does it leave correct work alone?

Question 5 asks whether each stop was needed. This one asks whether anything correct was stopped, or changed into something wrong.

- **SETTLED BY**: the hook run over a week of real commands, with everything it stopped or changed read: how many commands there were,
  how many it stopped or changed, and how many of those were correct as they stood.
  The commands are in the sessions' transcripts; where all of them take over 10 minutes, a sample named beforehand, asked by one process beside the
  plan section and the tests (`TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out`). `make hookbench` is no such week: it keeps only the commands holding a British
  spelling or a forbidden dash, so it settles this for the house-style hook alone.
- **DEEPER WHEN**: one of them was correct. Then that command becomes a test, the hook is mended, and the week is run again.
- **What happened**: the hook that limits waiting took the word "until", in the reason given for a wait, for the start of a loop. It
  put its time limit in the wrong place, and the command could not run.
- **It would have caught**: that hook, probably, if a command worded like it was in the week.
- **From**: the trial below (467 T60); the GM's sign-off, 2026-12-22.

# Tried on five past cases

This was done on paper, from the records. All five are hooks that went wrong. The first two were named in the task. They are also
where some of the questions come from, so the list was bound to catch them, and that proves little. The other three are the
examples [types.md](types.md) gives of a hook. They were chosen because no question was written from them, and each went wrong in a
different way.

| Case | What went wrong | Caught by |
|---|---|---|
| **The tree sync at each prompt** (494 T93) | Copying the latest work into the session's tree at each of the GM's messages was left from an older way of working. Three tasks had timed it, trimmed it or taken a part out. A fourth was filed to make it faster before he asked if it was needed. | **1** |
| **The idle-builder hook** (470 T133) | It was changed to work out for itself which task was waiting, as the session's word had been wrong. It then stopped the session with every builder busy, once for each task, and each look took 3.8 to 14.5 seconds. | **6**, then **4** |
| **The hook cut off after a minute** (477 T180) | Twice in a row it was cut off at 60 seconds and its answer thrown away. Its program was out of date, so it had begun to rebuild it, and waited behind other builds. | **7**, and **4** if timed on a busy machine |
| **The question refused twice** (467 T22) | An offer to the GM had been checked and kept in the morning. Put in other words five hours later, it was refused as unchecked. | **6** |
| **The broken wait** (467 T60) | The hook that limits waiting adds a time limit to a command. It took the word "until", in the reason given for the wait, for the start of a loop. It put the limit in the wrong place, and the command could not run. | **none** |

What the trial shows:

- **Four of the five were caught, but only two of the three that count.**
- **On the prompt sync**, the question was sure to catch the fourth task. Whether the sync was already unneeded at the first of them,
  the records read here do not say.
- **On the idle-builder hook**, the slowness was older than the change: the version before was as slow. The change made more stops
  pay for it. Question 4 would have found it at either time.
- **The broken wait shows a gap.** No question asks whether a hook leaves correct work alone. None of the notes or mistakes we
  collected asks it either, so it was not on the list then. The GM has since added it, as question 10.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long the answers take. That needs real use.

**Does the cheap look still catch them?** The table was made before the questions had their two lines, so each case was gone through
again on paper, on 2026-12-21. The answer is the same four:

- **The idle-builder hook, the hook cut off after a minute and the question refused twice** are caught by the cheap look alone.
- **The prompt sync** is not. It did serve a live rule, that new work starts from the latest code, so the cheap look says yes. It is
  caught only because its tasks were about speed, which is one of the things that sends question 1 deeper. That line was written with
  this case in mind, so it proves little.
- **The broken wait** was still missed by the nine questions of that day. Question 10 was added for it.

# What was left out, and where it went

The two collections hold 9 questions under Hook and 8 under other types that name Hook as well. All 17 are in the list, joined where
two ask nearly the same thing. Question 3 and most of question 9 come from the questions asked of every type. The other questions of
that kind, such as "is it what was asked for?", are not repeated here.

# What the GM settled

On 2026-12-22 he accepted what the draft suggested, and left the rest to us:

1. **The tenth question is added**: "Does it leave correct work alone?"
2. **A small change to a hook answers only question 1 and those it touches.** The draft had no suggestion here, and this is the lighter
   way. The first twenty tasks that carry a list will show whether it is enough.
