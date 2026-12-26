# 492 T40: the coordinator's wakes after 477 T486 (its after-reading)

477 T486 (2026-12-13) made the lane write as `info`, waking nobody, the lines that owe the coordinating session nothing. The
question: did wakes per task ticked on `origin/main` fall below 477 T459's 1.5, and did the rules do what their replay said (13 of
71 waking lines, 18%, silenced)?

**Answer: the rules hold, and wakes per task did not fall.** Every line kind T486 silences stayed silent, but the whole count is
4.9 wakes a task over the 37 h the rules ran before the next change to them (477 T546), against 1.5: the GM was at work, and the
lane's other kinds of line, few in T459's 5 quiet hours, woke the session more.

Measured 2026-12-24 at 12:20Z, read-only. Wakes are counted, not timed; how long the work waited on one was not measured.

## What and how

`after.sh` beside this file runs 477 T421's `wakes.sh` (T459's method, unchanged) and sets apart what its two greps blur: ticks are
counted from subjects that are a tick, each task once, and the lane's wakes are matched to the waking `owed` lines since the one
before. The transcript is `~/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl`, the log `l7r-lane/lane.jsonl`.

    A=2026-12-13T06:09:37Z B=2026-12-13T11:24:39Z bash after.sh   # before-t459.txt: T459's window, 5.25 h
    A=2026-12-13T16:24:20Z B=2026-12-15T05:33:35Z bash after.sh   # live.txt: the rules running, 37.15 h
    A=2026-12-14T10:09:42Z B=2026-12-15T05:33:35Z bash after.sh   # on-main.txt: T486 on origin/main too, 19.39 h

- 16:24:20Z is the landing tier's runner's first start after T486 reached `develop` (promoted 15:32:38Z). Before it the old build
  still wrote: a refused brief woke at 16:12:34Z, a blank heading at 15:57:56Z.
- 10:09:42Z on 2026-12-14 is the first push of `origin/main` holding T486 (`ff108897f8`; `git reflog show origin/main`).
- 05:33:35Z on 2026-12-15 is 477 T546's commit, which changes the rules again.
- The lane wait takes the new build at each restart. 477 T494 also gave the lane's lines to a watchdog, whose wakes `wakes.sh` files as
  "background: other" and "Stop hook feedback"; they are added to the lane's here.

## Figures

| | T459's window | rules running | on origin/main |
|---|---:|---:|---:|
| hours | 5.25 | 37.15 | 19.39 |
| wakes, all | 23 | 296 | 119 |
| of them the GM's messages and the hourly check | 0 | 76 | 34 |
| of them the lane's (lane wait or watchdog) | 15 | 117 | 51 |
| tasks ticked on origin/main | 16 (T459: 15) | 60 | 49 |
| of them dispatched inside the window | 13 | 33 | 8 |
| **wakes per task ticked on origin/main** | **1.4 (T459: 1.5)** | **4.9** | **2.4** |
| the same, the GM's and the hourly check left out | 1.4 | 3.7 | 1.7 |
| the lane's wakes per task ticked | 0.9 | 2.0 | 1.0 |
| the lane's wakes an hour | 2.9 | 3.1 | 2.6 |

The last column flatters: 39 of its tasks came by one catch-up commit at 00:45Z on 2026-12-15, their builders mostly run before it.

T486's own rules, in the 37.15 h:

| line kind | T459's window | rules running |
|---|---:|---:|
| a refused run-list brief, waking | 3 | 0 |
| a refused run-list brief, `info` | 0 | 19 |
| an end with its heading blank, waking | 8 | 0 |
| an end owing nothing, `info` | 10 | 35 |
| an end owing the session, waking | 3 | 51 |
| the frozen tier's line said twice for one ceiling | not read | 0 of 6 |

So 19 of the 234 lines that would have woken (215 did) were silenced as refused briefs: 8%, against the replay's 11% for that kind
(8 of 71) and 18% in all. The blank headings now name their items, as built, and save no wake.

What the 117 lane wakes carried: a run-list line alone 27, one beside another kind 23, other kinds alone 48, no waking line 19
(the watchdog's own ends). In T459's window 12 of 15 carried a run-list line. The most common other kinds, in lines:

| kind | lines, rules running | distinct of all, commits and numbers aside, 2026-12-17 to 24 |
|---|---:|---|
| a landing batch's own lines (red, ended, held) | 44 | 134 of 172 |
| the correctness tier's snapshot red (`check-red`) | 34 | 60 of 84 |
| its snapshot reverting what `develop` holds (`reverts-develop`) | 28 | no line |
| a promotion's tick refused (`promotion-tick`) | 17 | no line |

27 of the `check-red` lines and all 28 `reverts-develop` lines were one line said again for each new snapshot (from 15:32:44Z). In
the last 7 days' log the first is said once and the second not at all, so nothing is filed for them.

## Was a wake the session owed missed?

One was, for a minute, and its cause is gone. Of the 37 refusals logged in the window, one said no builder had started yet its pool
tree stayed held (lane-468's fix-up, r512, 02:02:58Z). It was written `info`; the batch's next line woke the session at 02:04:10Z.
The lane now releases the tree and tries again (`rust/gate/crates/lane_dispatch/src/dispatch/run/launch.rs`), and no such refusal
has been logged since.

Three refused tasks and one repair were never dispatched after. 477 T498 was built by hand that day, and main r517 was refused as
the correctness tier's own. 477 T495 and T497 were refused by the scheduling policy, in silence, and are still open (492 T45, T42);
whether the session owed them an act then, the log does not say. A refusal no time clears now says so in its line and is passed over
(`dispatch/run.rs` there), still as `info`.

## Today

The same figure cannot be read now: over 2026-12-23T12:00Z to 12-24T12:00Z the session in use (`dee7e504`) had 622 wakes, 148 of
them counted as the GM's messages, and no task was ticked on `origin/main` (18 on `develop`).

## Reading

Wakes per task ticked is a poor measure of these rules: it moves with how much the GM writes and with when a landing catches up its
ticks. T486's rules only take wakes away, so undoing them would add up to 19 waking lines here; they stay. A later reading should count waking lines a
run-list end: 14 for 21 ends in T459's window (0.67), 55 for 89 here (0.62).
