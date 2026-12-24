## 2026-09-30: a loop outside every session marks a stall (feature 295 item 4)

- **Weighed**: how a stall reaches the GM, and whether the loop may type into a session. Both were put to him and are answered in the
  spec's clarifications (`specs/295-hook-misfires-and-silent-stalls/spec.md`). That file is a session's, not a record of his
  words, so the label is `CONVENTION`.
- **Taken**: the tab's title and the bell (`tab_marked`), and one nudge a stall on an empty input line (`nudged_in_own_pane`). The hour of
  `stall_shape` is the request's own. Every live session is judged, so one with no pane has its host's tab (`host_tab_marked`). The loop is
  started by a prompt (`loop_outside_sessions`), and `retry_wait_exempt` asks for a live runner and a current line.
- **Rejected**:
  The timed check inside the session, which dies with it.
  Judging interactive sessions alone: the stall that prompted the item was a headless session's (the spec review's round 1).
  Typing into a host's tab: the GM approved the stalled session's own pane only (round 2).
  A retry line alone as proof of a wait: three trees held a stale one (the plan review's round 1).
- **Reopens**: a stall found by hand that the loop did not mark.
- **Measurements**:
  - `measurements/results/2026-12-24T20-35-46Z/`: 12 stalls marked or logged in 48 days, 5 of them nudged; 315 long makes told, and 31 processes
    named as left behind.

## 2026-11-09: a make that runs too long is told (449 T067)

- **Weighed**: a check spun for 4 hours and 10 minutes beside a session that went on answering, which no rule on silence sees. The
  commit, b4f5afd072, names the GM's ask of that day; no feature, task or `docs/gm-rulings.md` entry records it.
- **Taken**: `long_make_told`, at 30 minutes.
- **Rejected**: ending the make, since only the session knows whether it is meant to be long.
- **Reopens**: over the last 50 landed tasks, more than 10% told of a make that was at work and needed nothing (a GUESS), each telling
  taken as a task of its own: a bound from above, since the log names no task.

## 2026-11-27: the session that waits on its lane is no stall (461 T12, 461 T47)

- **Weighed**: the coordinating session ends its turn on `make lane-wait` while a batch runs, and each nudge over that wait would be a
  wake the lane's design does not list.
- **Taken**: `own_lane_wait_exempt`; and `long_make_told` passes over that make while the exemption holds.
- **Rejected**:
  A live runner alone, which would exempt every session of the tree (461 T12's first plan review).
  Any wait in the tree, since nothing ties it to the session judged (its second).
  Leaving out the whole long-make check during a wait: a long `make static` beside it would go unseen (461 T47).
- **Reopens**: a session that waited on the lane and had in truth stopped.

## 2026-12-03: a lane wait is never told as a long make (468 T137)

- **Weighed**: `make lane-wait` had come to outlive an idle lane, so the condition of a live runner made the warning fire on a healthy
  wait, at 44 minutes and at 1 hour 9 minutes on that day.
- **Taken**: `long_make_told` always passes over it.
- **Rejected**: judging the wait by the age of the lane's last event. It was the longer route, and the wait itself reports a dead
  runner over an open batch.
- **Reopens**: a lane wait that hung and was found by hand.

## 2026-12-12: two more makes that wait by design (477 T397, 477 T398)

- **Weighed**: `make wait-for` with `make owe`, and `make watchdog`, were new makes that run until they have something to say.
- **Taken**: `long_make_told` passes over them as it does the lane wait.
- **Rejected**: telling them like any other make, which would wake a session over a healthy wait.
- **Reopens**: a make of these that hung and was found by hand.

## 2026-12-13: a headless session's pane is not its own (477 T509)

- **Weighed**: a builder's stall retitled the GM's own tab, because the builder's record named the pane it was started from.
- **Taken**: `host_tab_marked` reads that pane as nobody's: not the session's own, and not a host's.
- **Rejected**: marking a headless session nowhere. Where a host rule holds, the tab found is that of a session it works for,
  which the design of feature 295 means to mark.
- **Reopens**: a tab marked for a session its reader has nothing to do with.

## 2026-12-17: a process nobody reaps is named (477 T753)

- **Weighed**: a pipeline 20 hours old kept a finished agent showing as at work, and a test's stand-in had lived for over 3 days.
- **Taken**: `leak_named`, at 6 hours.
- **Rejected**:
  Passing over every wait that is long by design, as `long_make_told` does: both leaks were waits (the plan review).
  Killing what is found, for the reason `long_make_told` kills nothing.
- **Reopens**: a leaked process found by hand that the log does not name.

## 2026-12-22: the lane's watchdog is watched too (502 T36)

- **Weighed**: the loop marking sessions alone, or also asking at each pass whether the lane's watchdog runs.
- **Taken**: asking (`lane_watchdog_watched`), as `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake` rules.
- **Rejected**: sessions alone. The lane's watchdog was down from 2026-12-21T13:35Z to 2026-12-22T18:25Z and nothing said so.
- **Reopens**: the lane's watchdog found down by hand with no line in either log.

## 2026-12-23: a workflow's agents count as the session's (502 T62)

- **Weighed**: a workflow's agents write one directory deeper than others, so a session silent for an hour while its workflow
  wrote was judged stalled and nudged.
- **Taken**: `stall_shape` reads those transcripts too.
- **Rejected**: reading the session's direct agents alone, for that false stall.
- **Reopens**: a session at work marked as stalled.

## 2026-12-24: the entries that run the watchdog are passed over (commit 6368bbd47c)

- **Weighed**: the hooks that run the lane's watchdog and its guard now last as long as the session, so `leak_named` would name
  each. No task records the change; the commit names the GM's ask of that day for the guard.
- **Taken**: `leak_named` passes over the two entries as it does `make watchdog`.
- **Rejected**: naming them, since they run by design until they have something to tell.
- **Reopens**: one of them found left behind by a session that had ended.
