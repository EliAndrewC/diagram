# 477 T459: the coordinator's wakes under run-dispatch=runner, the run list of 04:52:52Z read on origin/main

Measured 2026-12-13 at 11:25Z by 477 T459's builder (itself a task of the run list of 10:51:24Z, started by the runner),
read-only. T421's interim reading is `../477-t421-run-dispatch-wakes/results.md`; this one uses its method unchanged.

## What and how

The same script, `../477-t421-run-dispatch-wakes/wakes.sh` with its `classify.jq` (T458's `make measure wakes` is not built
yet), over the coordinator's transcript `~/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl`:

    A=2026-12-13T03:48:44Z B=2026-12-13T11:24:39Z bash docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh

Its output is `trial.txt` beside this file, and each wake with its kind is in `kinds.txt` (a timestamp and a kind, no text).
Windows:

- baseline: 2026-12-12T04:40:00Z .. 19:54:00Z, 15.23 h (T416, T421);
- trial, whole: 2026-12-13T03:48:44Z (the GM set the knob) .. 11:24:39Z (this builder's `run-dispatch`), 7.59 h;
- trial, after T421: 06:09:37Z (T421's `run-dispatch`) .. 11:24:39Z, 5.25 h: every task ticked on `origin/main` in it is a
  run-list task, and no hand-dispatched builder reported in it.

Each lane-wait wake was matched to the lane log's `owed` lines written since the wake before it (`l7r-lane/lane.jsonl`, `event`
`owed`).

## The task line's condition, read

The task waits "once the run list of 2026-12-13T04:52:52Z is ticked whole on origin/main (its run-landed moves)". No `run-landed`
move has been written, and none can be for that list:

- of its 19 tasks, 15 are ticked on `origin/main` and 2 withdrawn there (477 T429, T430); 477 T421 is open (handed in, its
  commit on `origin/main` at 06:22Z; its end owed the session, `FOR THE SESSION` blank, T460's defect) and 477 T450 is open (its
  brief refused at 07:42:51Z for memory, never briefed again: not in the lists of 09:02:53Z or 10:51:24Z);
- `landed` in `rust/gate/crates/lane/src/dispatch/run.rs` reads only the run list that stands now
  (`l7r_shared::pool_hold::run::read`), so a list set again before it lands (09:02:53Z, 10:43:02Z, 10:46:42Z, 10:51:24Z) never
  gets its `run-landed` line. Filed as T468.

So this reading takes the list as it stands, 17 of 19 settled on `origin/main`, rather than wait for a move that will not come.

## Figures

| wakes, by kind | baseline (15.23 h) | T421 interim (2.34 h) | trial, whole (7.59 h) | trial, after T421 (5.25 h) |
|---|---:|---:|---:|---:|
| the GM's messages | 41 | 7 | 7 | 0 |
| compaction continuation | 1 | 0 | 0 | 0 |
| Stop-hook feedback | 12 | 2 | 9 | 7 |
| builder report, owes | 34 | 2 | 2 | 0 |
| builder report, nothing owed | 6 | 1 | 1 | 0 |
| other agent finished | 39 | 2 | 3 | 1 |
| the lane wait (`make lane-wait`) | 16 | 5 | 20 | 15 |
| other background command or notice | 2 | 0 | 0 | 0 |
| **total** | **151** | **19** | **42** | **23** |
| wakes an hour | 9.9 | 8.1 | 5.5 | 4.4 |
| wakes an hour, the GM's messages left out | 7.2 | 5.1 | 4.6 | 4.4 |
| tasks ticked on origin/main | 42 (T416: 34) | 14 | 37 | 15 |
| of them run-list tasks | 0 | 0 | 20 | 15 |
| **wakes per task ticked on origin/main** | **3.6 (T416: 4.4)** | 1.4 | **1.1** | **1.5** |
| wakes per run-list task ticked on origin/main | - | - | 2.1 | 1.5 |

The whole trial's 37 ticks hold 17 that are not the runner's, all before 05:10Z: 3 hand-dispatched tasks promoted (477 T413,
T426, T436), 9 the lane ticked as owed (477 T372-T417, 483 T51) and 5 ticked as on main by another route (477 T379, T396,
T407, T411, 485 T02); so its 1.1 flatters the runner. The window after T421 is
the clean one: 15 tasks, all run-list, 23 wakes, **1.5 wakes per task on origin/main against the baseline's 3.6** (4.4 by T416's
count), the GM silent in it as in neither earlier window. With the GM's messages left out of both, the rate an hour fell from
7.2 to 4.4.

## The run list's moves (03:48:44Z .. 11:24:39Z)

| move | count |
|---|---:|
| run-dispatch | 29 |
| run-ended, owes false (no wake) | 14 |
| run-ended, owes true | 13 |
| run-refused | 4 (477 T446 04:39Z, the clone's commit; 477 T450 07:42Z, memory; 483 T59 10:45Z and 10:50Z, its procedure's opening check) |
| run-landed | 0 |

Run-list ends owing nothing: 14 of 27 (52%), against T421's interim 4 of 6 and the baseline's 6 of 40 builder reports.

What ended each of the 20 lane-wait wakes:

| cause | wakes |
|---|---:|
| a run-list builder's end owing the session (T451, T54, T421, T431, T55+T428, T57, T445+T423, T443, T463, T59, T455) | 11 |
| a run-list brief refused (T446, T450, T59 twice) | 4 |
| an owed tick the lane could not make (477 T402 04:30Z; T441, T442 09:10Z) | 2 |
| a promotion's refused tick (check-2464, 05:09Z) | 1 |
| a batch red in what one pass fixes (lane-441, 10:25Z), read at 10:40Z with two landings | 1 |
| the runner not running with lane-444 open (11:20Z) | 1 |

So 15 of the 20 are run-list items. Of the 11 owing ends, 9 woke with a blank `FOR THE SESSION:` (their items bulleted under the
heading; T460, filed by T421), so the session opened each report to learn what it owed.

## Reading

Wakes per task ticked on origin/main fell from 3.6 (4.4) on 2026-12-12 to 1.5 over the 5.25 h the runner alone fed main, and
to 1.1 over the whole trial. The builder-report wakes are gone (0 after T421, against 40 in the baseline); the lane wait now
carries the run list's waking ends instead, at 2.9 an hour against the baseline's 1.05. Half the ends still wake (13 of 27), and
most of those say nothing in their line (T460). The figures are one night's, the GM away for most of it.
