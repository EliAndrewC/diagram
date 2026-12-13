# 477 T421: the coordinator's wakes under run-dispatch=runner, an interim reading

Measured 2026-12-13 at 06:10Z by 477 T421's builder (itself the run list's 12th task, started by the runner), read-only.

## What and how

477 T416 set the knob `run-dispatch` (`session` | `runner`); the GM set it to `runner` at 2026-12-13T03:48:44Z (lane log `knob`
event, RN-191). T416's plan section measured the baseline: the coordinator's transcript
(`~/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl`), its `user` entries carrying no tool result, over
2026-12-12 04:40Z-19:53Z, 151 wakes.

The same method here, run by `wakes.sh` beside this file (`A=<ISO UTC> B=<ISO UTC> bash wakes.sh`), classifying each wake by its
text with `classify.jq`, counting the tasks named by the `ticked` commits of `origin/main` and `develop` in the window (a commit
ticking several counts each), and listing the lane log's `run-*` moves. Windows:

- baseline: 2026-12-12T04:40:00Z .. 19:54:00Z, 15.23 h;
- trial: 2026-12-13T03:48:44Z (the knob) .. 06:09:37Z (this builder's `run-dispatch`), 2.34 h.

The baseline's wake counts reproduce T416's exactly (151; 40 builder reports, 6 of them nothing owed; 16 lane waits). Its task
count does not: T416 wrote 34 ticked on `origin/main`; this script finds 39 ticked commits naming 42 tasks in the window (T416's
`git log --since 2026-12-12` read in local time, -05:00, and at an earlier moment). Both are given below.

## Figures

| wakes, by kind | baseline (15.23 h) | trial so far (2.34 h) |
|---|---:|---:|
| the GM's messages | 41 | 7 |
| compaction continuation | 1 | 0 |
| Stop-hook feedback | 12 | 2 |
| task notification: builder report, owes | 34 | 2 |
| task notification: builder report, nothing owed | 6 | 1 |
| task notification: other agent finished | 39 | 2 |
| task notification: the lane wait (`make lane-wait`) | 16 | 5 |
| task notification: other background command | 1 | 0 |
| task notification: other (a Stop hook notice) | 1 | 0 |
| **total** | **151** | **19** |
| wakes an hour | 9.9 | 8.1 |
| wakes an hour, the GM's messages left out | 7.2 | 5.1 |
| builder-report wakes an hour | 2.6 | 1.3 |
| lane-wait wakes an hour | 1.05 | 2.1 |
| tasks ticked on origin/main | 42 (T416: 34) | 14 |
| wakes per task ticked on origin/main | 3.6 (T416: 4.4) | 1.4 - see below, not the trial's |
| tasks promoted onto develop | 36 | 8 |

The trial's three builder-report wakes are all of builders the session dispatched by hand before the knob (477 T413, T426, the
T436 finish); its two other agents are 477 T436's first builder (its notification names no report) and an escalation-check.

**The trial's 14 tasks on origin/main are none of the run list's**: all 14 came in lane-436 (landed 03:55:33Z, handed in before
the knob). No run-list task has reached origin/main: the next batch, lane-437, has been red since 04:41Z awaiting its fix-up
(r483). So the task line's figure, wakes per task ticked on origin/main under the runner, cannot yet be read; it is filed as
**T459**, to run once the run list's `run-landed` moves stand.

## The lane log's run-list moves (2026-12-13T03:48:44Z .. 06:09:37Z)

| move | count | detail |
|---|---:|---|
| run-dispatch | 9 | 485 T15 (run list of 03:52:54Z); 477 T451, T452, T446, 483 T50, T54, T35, 485 T07, 477 T421 (run list of 04:52:52Z) |
| run-ended, owes false | 4 | 485 T15, 483 T50, 477 T452, 477 T446 - no wake (an `info` owed line each) |
| run-ended, owes true | 2 | 477 T451 (T456 held, a fold question), 483 T54 (a stray empty scratch file committed) |
| run-refused | 1 | 477 T446 at 04:39:29Z: `builder-tree` refused, the clone's HEAD holding a commit staging lacked; dispatched again at 05:14:27Z under the next run list |
| run-landed | 0 | none: no run list wholly on develop or main yet |

Each of the 5 lane-wait wakes, matched to the owed line that ended the wait (lane log `owed`, within a minute before it): 04:30:24Z
an owed tick (477 T402); 04:39:55Z the run-refused above; 05:09:45Z a promotion's refused tick (check-2464); 05:47:59Z 477 T451's
run-ended; 05:55:10Z 483 T54's run-ended. So 3 of the 5 are run-list items, each owing the session something.

Run-list outcomes waking the session: 3 of 7 (2 owing ends and the refusal), against every one of the 40 builder reports on
2026-12-12 (a hand-dispatched builder's end always wakes, owing or not). Run-list ends owing nothing: 4 of 6 (67%), against 6 of
40 (15%) of the baseline's builder reports - the 4 woke nobody.

## Found

- 477 T451's waking owed line reads `FOR THE SESSION:  (its report ...)`, its items dropped: its report puts them as bullets on
  the lines under the heading, and `report_of` (`rust/gate/crates/lane/src/dispatch/run.rs`) reads the heading line alone. The
  wake fired as it should; the session must open the report to learn why. Filed as **T460**.
- This analysis repeats at T459 and at T446's before-and-after: filed as **T458**, an `l7r-gate measure wakes` subcommand from
  `wakes.sh` and `classify.jq`, these two windows its fixtures.

## Reading

Interim, 2.34 h into the trial: the runner took 9 run-list dispatches off the session and 4 of its 6 builder ends woke nobody,
where on 2026-12-12 every builder's end woke the session. Wakes an hour fell from 9.9 to 8.1 (7.2 to 5.1 leaving out the GM's
messages), with the trial window still carrying three hand-dispatched builders' reports from before the knob. Whether the wakes
per task landed on main fall is T459's, once the run list lands.
