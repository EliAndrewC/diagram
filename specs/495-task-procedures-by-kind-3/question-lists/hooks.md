# The question list for a hook

A draft for the GM's review (495 T40, 2026-12-19). Nothing reads this file, and nothing is in force until he signs it off.

A hook is a rule that steps in by itself while a session or a builder is working ([types.md](types.md)). These nine questions are for
a **new** hook, a **changed** one, and a **standing** one that is being looked at again. Each is answered with the evidence named
under it; "yes" or "no" alone is not an answer. They go in order: if the first answer is "not needed", the hook is
removed and the rest are not asked.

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

# The questions

## 1. Is it needed at all?

What would go wrong without it? Can that still happen? Does something else already catch it? Ask this of each step inside the hook
too, and before any work to make it faster.

- **Evidence**: the failure it was built for, with its date; what has changed since; everything else that now watches for the same
  thing. For a standing hook, also its last 30 days of firings (`make guard-log GUARD=<name> SINCE=<date>`) and what each one led to.
- **What happened**: the session was asked at dozens of turns in one day whether work was scheduled, after three other things had
  begun to watch for that.
- **It would have caught**: that hook, when the first of the three others arrived.
- **From**: RN-140, RN-198, RN-212, RN-217; the GM's "still serving its purpose".

## 2. Is a hook the best way to do it?

Could a clearer instruction do, or a tool that does the work itself? Could it run once, or somewhere else, and not every time?

- **Evidence**: each of those ways, with the reason it was not taken. "Nobody considered it" is an answer, and means go back.
- **What happened**: for two weeks a hook stopped the session to make it hand out the next task. Then the program that runs the lane
  was set to hand out the listed tasks itself.
- **It would have caught**: the stops themselves. They were asking a person for something a program could do.
- **From**: RN-086, RN-087, RN-091, RN-098, RN-190, RN-217; the GM's "a better way to do it".

## 3. Have we tried this before, or has the GM ruled on it?

- **Evidence**: what a search of his rulings, the reviewer notes and the audit register found, with the words searched for. If
  something like it was taken back, what is different now.
- **What happened**: a hook that stopped the session to keep it busy was retired. One like it was back three days later.
- **It would have caught**: the second hook, before it was built.
- **From**: RN-010, RN-029, RN-063; reversed: pool-idle-queue.

## 4. What does it cost on an ordinary day?

Count seconds, extra turns and tokens, on the days when nothing is wrong. Those are nearly all days.

- **Evidence**: the usual time, the slowest tenth and the slowest of all, taken while the machine is busy; the extra turns in an hour;
  the length of its message times how often it appears. `~/.claude/guard-log/stop-timing.tsv` has every hook that runs when
  a session stops. It has the others only when they take over a second, so those must be timed for this answer.
- **What happened**: the usual wait each time the session stopped went from 0.13 to 10.2 seconds in a month.
- **It would have caught**: each addition to that wait as it was made, and not the sum of them a month later.
- **From**: RN-085, RN-086, RN-134, RN-146, RN-196; the GM's "how long it takes".

## 5. How often does it step in, and was it needed each time?

A hook is the safety net, not the normal way the work gets done. A stop is needed only if it asks for a decision that this session
alone can make.

- **Evidence**: for a standing or changed hook, its firings in the last week and the times its way round was used (`make guard-log`),
  with 20 of them read, or all if fewer: what did each change? For a new hook, how often it would have fired over last week's work.
- **What happened**: 37 turns were forced in one morning, and about 14 of them needed no decision. The idle-builder hook later
  stopped most of the session's turns for two days.
- **It would have caught**: both, from the first day's log.
- **From**: RN-001, RN-009, RN-028, RN-032, RN-070, RN-091; reversed: plan-gate-escape, check-tier-checks.

## 6. Can whoever it stops do what it asks, and does one answer clear it?

- **Evidence**: a test for each state in which the answer is impossible: every builder busy, memory short, the lane held, or
  something else waiting for this very answer. A test that the same thing is not refused again once it is answered. The message
  says how to get past the hook when it is wrong.
- **What happened**: with every builder busy, the idle-builder hook asked for a task to be handed out. Once told why not, it asked
  about the next task.
- **It would have caught**: that hook, before it was in use. Nobody had tried it with every builder busy.
- **From**: RN-085, RN-086, RN-200; reversed: lane-hold; sites 3; conversions 12 to 14.

## 7. If it breaks, can everyone still work, and how does the fix reach them?

Breaking includes being too slow and being cut off. "Still work" includes still being protected.

- **Evidence**: what happens when it crashes, when it is cut off at its time limit, and when its program is out of date, each one
  tried. Its own limits fit the things they wait for. Which copy of it sessions run, how long a fix takes to get there, and whether
  this hook or a check it feeds could hold up its own fix.
- **What happened**: a hook waited 45 seconds for a build that took over 60, then used the old build anyway. Another time three
  fixes to hooks waited over two and a half hours, because sessions ran main's copy and main was standing still.
- **It would have caught**: the 45-second wait, for certain. It would have shown the three fixes' delay was possible, not prevented it.
- **From**: RN-025, RN-066, RN-101, RN-116, RN-183.

## 8. Having fixed the fault we were shown, did we look for others like it?

- **Evidence**: the cause in one sentence; the search made for the same cause elsewhere, in this hook and the others; what it
  found, each thing fixed or filed.
- **What happened**: the GM had to point out wasteful hook messages three times. Each time, the ones he named were fixed and others
  were left for him to find.
- **It would have caught**: the second and third times.
- **From**: RN-070.

## 9. What will show whether it works, and when do we look?

- **Evidence**: the figure as it is today, the figure that would mean "take it out", and the date someone looks, in its entry in
  the audit register. For a standing hook, what was found the last time.
- **What happened**: a hook was built to ask for a written handover and a restart. The GM chose another way that same week. In 17
  later chances it did not fire, and it was retired within a week of being built.
- **It would have caught**: little there, as that hook was looked at soon. But on 2026-11-26, 254 of the 267 things in force had no
  record of whether they worked.
- **From**: RN-001, RN-002, RN-013, RN-015, RN-020, RN-029, RN-136; reversed: coordinator-handover.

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
  collected asks it either, so it is not on the list. It is put to the GM below.
- **The trial does not show** whether someone in a hurry would answer honestly, or how long the answers take. That needs real use.

# What was left out, and where it went

The two collections hold 9 questions under Hook and 8 under other types that name Hook as well. All 17 are in the list, joined where
two ask nearly the same thing. Question 3 and most of question 9 come from the questions asked of every type. The other questions of
that kind, such as "is it what was asked for?", are not repeated here.

# What the GM is asked

1. **Should a tenth question be added: "Does it leave correct work alone?"** The evidence would be the hook run over a week of real
   commands, with everything it stopped or changed read. It would likely have caught the broken wait. We suggest yes.
2. **Is nine or ten too many for a small change to a hook?** It could answer only question 1 and those it touches.
3. **Is any question here wrong, missing, or one you no longer care about?**
