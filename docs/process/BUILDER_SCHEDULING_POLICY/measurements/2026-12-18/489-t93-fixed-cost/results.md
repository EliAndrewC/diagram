# 489 T93: what a builder pays per task whatever its size, and what batching small tasks would save

Measured 2026-12-18 by 489 T93, for the GM's question of that day (489#8). No source was changed.

## The short answer

- **No rule for offering small tasks together is earned.** Joining tasks of at most 150 landed lines that share a crate and were open
  at once, up to three a builder, would have saved 1.6 to 6.4 h of 285 h of builder time (0.6 to 2.2%). With every fixed step of each
  later task counted as saved whole it is 10.4 h (3.7%).
- **It costs about as many tokens as it saves, or more.** The second task is worked with the first one's context still carried: 11.6 M
  input-token equivalents added, against 4.4 to 9.4 M saved.
- **The fixed steps are most of a task, 60% of its minutes, but few small tasks could be joined.** Of 172 tasks of at most 150 lines,
  48 had a partner. And the largest fixed step, the checks, grows with the crates touched, so joining tasks does not make it free.
- **The size is not known when a task is offered.** Of tasks tagged `local`, 44% landed at most 150 lines. Joining by the tags `local`
  and `docs` instead puts 38 of 54 groups over the 300k context cap.
- **The bundle rule the handout already has (461 T225, `rust/guard/shared/src/builder_queue/policy/bundle.rs`) does worse than
  that.** Retiring it is the one lever found. It is not filed: 489 is at its cap of 100 tasks, so the session places it.

## What a task pays, by the lines it landed

Medians in minutes, one-task `fix` builders. `fixed` is the five steps before it, taken task by task, so it is not their sum. Lines
leave out specs, review ledgers and generated references.

| lines landed | tasks | brief | plan section and review | checks | filing | hand-in | fixed | reading and work | all | fixed, % of all minutes | turns, fixed of all | M tokens, fixed of all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 0-50 | 64 | 0.3 | 2.5 | 1.0 | 0.0 | 1.3 | 8.7 | 2.8 | 12.1 | 68% | 25 of 47 | 2.04 of 3.32 |
| 51-150 | 108 | 0.3 | 3.9 | 5.4 | 0.0 | 1.3 | 13.9 | 6.5 | 22.6 | 64% | 26 of 57 | 2.90 of 5.31 |
| 151-300 | 90 | 0.3 | 3.9 | 7.5 | 0.0 | 1.1 | 15.4 | 9.0 | 26.0 | 65% | 28 of 68 | 3.79 of 7.86 |
| 301-600 | 89 | 0.3 | 5.3 | 10.7 | 0.0 | 2.3 | 22.6 | 15.0 | 39.1 | 58% | 30 of 86 | 5.08 of 11.15 |
| 601 and up | 55 | 0.4 | 7.1 | 17.2 | 0.2 | 2.4 | 30.9 | 24.9 | 73.0 | 54% | 40 of 124 | 7.75 of 21.09 |
| all | 406 | 0.3 | 4.1 | 7.0 | 0.0 | 1.5 | 16.6 | 9.4 | 28.0 | 60% | 28 of 66 | 3.64 of 7.49 |

- **Only the brief and the hand-in are flat**: under 2 minutes together at most sizes. The plan step grows from 2.5 to 7.1 minutes, and
  the checks from 1.0 to 17.2.
- **The checks follow the crates**: a median 5.8 min where one crate is touched, 13.8 for two, 16.7 for three, 0 for none.
- **Much of the check time is repeat commands**: 63 of 101 h is every check command but a task's longest. That holds reds being
  mended and waits on a running check, so it is not all waste. 489 T86 and 494 T36 are open on it, so no task was filed.
- **The lane's share** is no builder's time. The correctness tier ran 2,720 min over 460 snapshots holding one hand-in, 5.9 min each;
  the median snapshot took 3.8 min with one hand-in and 8.0 with two.

## What the several-task hand-ins are

80 of the 813 hand-ins logged since 2026-12-09 hold several tasks, and 64 of those are the lane's own batch repairs. 11 are one task that took in a
filed one (`ALSO=`), and 5 were briefed as a bundle, the last on 2026-12-09. So bundles are not briefed now, though a brief may
hold three jobs.

## The replay

A task could join another where both were open when the first started, of one feature and sharing a crate (or a file).

| small is | joined by | at most | small tasks | groups | tasks in them | hours saved | % of builder time | M token equivalents saved | added | context, median and p90 | over 300k |
|---|---|---|---|---|---|---|---|---|---|---|---|
| at most 50 lines | crate | 3 | 64 | 3 | 6 | 0.1-0.3 | 0.0-0.1% | 0.4-0.6 | 0.5 | 177k, 177k | 0 of 3 |
| at most 150 | crate | 2 | 172 | 23 | 46 | 1.3-5.0 | 0.5-1.7% | 3.9-8.1 | 8.2 | 218k, 277k | 0 of 23 |
| at most 150 | crate | 3 | 172 | 21 | 48 | 1.6-6.4 | 0.6-2.2% | 4.4-9.4 | 11.6 | 250k, 298k | 2 of 21 |
| at most 150 | file | 3 | 172 | 12 | 27 | 0.7-2.4 | 0.3-0.8% | 2.2-5.0 | 6.5 | 228k, 298k | 2 of 12 |
| at most 300 | crate | 3 | 262 | 41 | 101 | 3.3-14.1 | 1.1-5.0% | 10.5-22.9 | 40.3 | 289k, 406k | 18 of 41 |
| tagged local or docs | crate | 3 | 304 | 54 | 139 | 7.9-30.6 | 2.8-10.7% | 20.6-47.5 | 115.6 | 387k, 536k | 38 of 54 |
| the handout's own rule | its line | 3 | 141 | 6 | 14 | 0.5-2.9 | 0.2-1.0% | 1.8-3.8 | 8.4 | 348k, 487k | 3 of 6 |

- **Low** saves the brief and the hand-in of every task but the first. **High** adds half of its plan step, and all of the group's
  check time but that of the one task that checked longest.
- **The overlap waits it would have ended**: at most 7.5 h over the 6.4 days, for tasks of at most 150 lines. These are hours a task
  stood open while a held tree worked the same crate and another tree stood free. They delay that task; they cost no builder time
  where the free tree had other work.

## The risk side

- **A put-back takes the mates with it.** The lane put back 53 of 406 one-task hand-ins (13%): 8% at up to 50 lines, 20% past 600. The
  median return took 21 min, the 90th percentile 61. In the 150-line replay 8 mates would have been put back with another task: 2.7 h
  of waiting, as much as the 2.7 h of the correctness tier that 27 fewer hand-ins would have saved.
- **Context**: a one-task builder ends at a median 156k, 22 of 406 past 300k. Three tasks of at most 150 lines end at a median 250k.

## The rule

The run list goes on offering tasks one at a time, and the handout's own bundle stays as it is until the session decides on it. Ask
again if either of these changes:

- the fixed steps of a small task pass 17 min (twice today's 8.7 for a task of at most 50 lines), or
- tasks of at most 150 lines with an open partner pass half of them (48 of 172 now, 28%).

Both lines are GUESSes; no count sized them.

A task absorbed on sight (`ALSO=`) is another matter: the builder already holds the code, and nothing here says to stop it.

## How it was measured

    python3 find.py > builders.tsv    # the 750 builder transcripts written since 2026-12-09
    python3 steps.py                  # every second, turn and token of each booked to one step
    python3 landed.py                 # each hand-in's diff, and when each task line was first committed
    python3 replay.py > tables.md     # the tables, and tasks.tsv, a line a hand-in

The first three write files left out of the record (5 MB, made again by the commands while the transcripts last); `tasks.tsv` keeps the
per-task figures. Every session's steps sum to its wall time. A token equivalent weighs input 1, a one-hour cache write 2, a cache read 0.1 and
output 5.

## Limits

- **The window is 2026-12-12 to 12-18, not from 12-09.** 159 of the 614 hand-ins have no builder transcript left, 137 of them from
  12-09 and 12-10.
- **The steps are read from commands by rule**, not by hand. A read after a check counts as checks until the next edit, so `checks`
  is high and `work` low by some minutes. The fixed share and every saving above are therefore high rather than low.
- **The replay never ran.** Whether a builder reads less for a second task in a crate it knows is not counted; nor is a builder
  doing worse work late in a long context. 8 real fix hand-ins of two tasks took a median 59 min against 28 for one, too few
  to compare by size.
- **"Small" is the landed size**, known only afterwards, so the replay's groups are better than any rule could pick.
- The handout's own rule was replayed in Python from the task line, its GM quotations left out and its new-mechanism test read from
  the kind tag; tasks in a queue file, which it never joins, were not told apart.
