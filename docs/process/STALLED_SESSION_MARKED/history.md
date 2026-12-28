## 2026-09-30: a loop outside every session marks a stall (feature 295 item 4)

- **Weighed**: a headless session once sat two and a half hours with its checks returned. The questions were how a stall reaches
  the GM, and whether the loop may type into a session. Both were put to him and are answered in the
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
  commit, b4f5afd072, names the GM's ask of that day; no feature, task or dated rulings file records it.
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
  Leaving out the whole long-make check during a wait: a long `make static` beside it would go unseen for as long as a wait
  is armed (461 T47's plan, Decision 1, `specs/461-landing-lane/archive/plan-done/005-T11-T73.md`).
- **Reopens**: a session that waited on the lane and had in truth stopped.

## 2026-12-03: a lane wait is never told as a long make (468 T137)

- **Weighed**: `make lane-wait` had come to outlive an idle lane, so the condition of a live runner made the warning fire on a healthy
  wait, at 44 minutes and at 1 hour 9 minutes on that day.
- **Taken**: `long_make_told` always passes over it.
- **Rejected**: judging the wait by the age of the lane's last event. The commit, ba69e7d799, gives both
  reasons: passing over the wait always was the easier route, and since 468 T129 the wait itself wakes on a dead runner over an
  open batch, so a warning with the runner gone was redundant.
- **Reopens**: a lane wait that hung and was found by hand.

## 2026-12-12: two more makes that wait by design (477 T397, 477 T398)

- **Weighed**: `make wait-for` with `make owe`, and `make watchdog`, were new makes that run until they have something to say.
- **Taken**: `long_make_told` passes over them as it does the lane wait.
- **Rejected**: telling them like any other make, which would wake a session over a healthy wait.
- **Reopens**: a make of these that hung and was found by hand.

## 2026-12-13: a headless session's pane is not its own (477 T509)

- **Weighed**: a builder's stall retitled the GM's own tab, because the builder's record named the pane it was started from.
- **Taken**: `host_tab_marked` reads that pane as nobody's: not the session's own, and not a host's.
- **Rejected**: marking a headless session nowhere. T509's line asked for that: a session with no pane of its own never marked
  on another's pane, its stall logged. The host's tab was kept instead, and T509's plan review ruled the departure legitimate:
  feature 295's FR-005c makes the mark on the host's tab the notice for a session with no pane, and the line taken literally
  would reverse that design (`specs/477-lane-builder-followups/plan-review.json`, T509-2).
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
  wrote was judged stalled and nudged. T62's task line is about another guard, which never saw a workflow's agents; its plan
  found this loop to be another site of the same cause and records the false stall
  (`specs/502-lane-builder-followups-9/archive/plan-done/041-T61-T62.md`).
- **Taken**: `stall_shape` reads those transcripts too.
- **Rejected**: reading the session's direct agents alone, for that false stall.
- **Reopens**: a session at work marked as stalled.

## 2026-12-24: the entries that run the watchdog are passed over (commit 6368bbd47c)

- **Weighed**: the hooks that run the lane's watchdog and its guard now last as long as the session, so `leak_named` would name
  each. No task records the change; the commit names the GM's ask of that day for the guard.
- **Taken**: `leak_named` passes over the two entries as it does `make watchdog`.
- **Rejected**: naming them: a log line for each session open past the bound, of a process meant to last as long as the session.
- **Reopens**: one of them found left behind by a session that had ended.

## 2026-12-26: the wait on `make watchdog` is no stall either (S1177)

- **Weighed**: a further attempt after 461 T12, 461 T47, 468 T137, 477 T397 and 477 T398, not enough because the rule was too loose:
  each named single commands, in two places. `make watchdog` became the session's one wake-up (477 T548) and stood in the long-make
  check alone, not in this exemption. The exemption also asked for the landing runner's command line
  alone, which the check tier's (staging to develop) does not have.
  On 2026-12-26 the coordinating session's watchdog ran beside that runner alone, and neither was matched.
- **Taken**: `own_lane_wait_exempt` passes a session's own `make watchdog` too, and either tier's runner counts as the lane's. The lane's
  waits are one list, `LANE_WAITS`, which `own_lane_wait_exempt` and `long_make_told` both read.
- **Rejected**: the watchdog with no live runner: the exemption still ends with the runner, as decided on 2026-11-27.
  `make wait-for` in the exemption: it is no wait on the lane, and wakes the session for its one condition alone.
- **Reopens**: a session that waited on its watchdog and had in truth stopped.

## 2026-12-28: a builder's own makes have a bound of their own (S1432)

- **Weighed**: a further attempt after 461 T47, 468 T137, 477 T397, 477 T398 and S1177, not enough because the rule was too narrow: each passed over a wait,
  and none asked whether a bound sized on gate runs fits a builder's runs. 293 of the log's tellings were of a builder's four makes. Of 40 drawn at
  random, 38 needed nothing; one was a run of old code its builder then stopped, one a hand-in stopped by a signal, its work
  already on staging, which its builder found by itself. None of the 292 with a transcript could reach its session, which was headless.
- **Taken**: `long_make_told` waits 2 hours for those four makes (`STALL_BUILDER_RUN`); the longest of 15,827 recorded runs took 67 minutes.
- **Rejected**:
  A higher bound for every make: a stuck gate run or filing in the coordinating session would go untold for as long.
  Passing the four over, as the waits are: a run stuck for good would leave no line anywhere outside its builder.
  Passing over headless sessions: a stuck make of any kind there would go unlogged.
- **Reopens**: a builder's make that hung for under 2 hours and was found by hand; or one told past 2 hours that needed nothing.
- **Measurements**:
  - `measurements/results/2026-12-28-s1432/`: the lengths of 15,827 runs of the four makes, 57 over 30 minutes and none over 67; and the ends of
    the makes told, 38 of 40 drawn at random needing nothing.

## Where the code and the text disagreed at the close-out (526 T49, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `unfinished` in `pass.rs` (526 T61): decided: "a HEAD the mirror's `main` does not hold". `long_run` in `pass.rs` (527 T38): decided: "a `make` running over 30 minutes in a session's clone, whatever the session is doing, is told to that session the same way, once per make".
- **Taken**: the text stands, decided before the conversion ("a HEAD the mirror's `main` does not hold"; a `make` running over 30 minutes in a session's tree, whatever the session is doing, is told to that session the same way, once per make), and the code is to follow for `long_run` alone (527 T38). 526 T61 is an open question, whether `stall_shape` should ask `develop` too; the rule stands until it is decided.
- **Rejected**: the text brought to the code: it would accept what the faults do: a silent session whose commits are on staging but not on main, with nothing else unfinished, is not marked or nudged (`unfinished` asks `staging` since commit 6a439af962, 2026-12-24; 526 T61's line describes the code before it, which asked `main`); a stuck make beside an older, already told one is not reported until the older one ends.
- **Reopens**: a session whose commits are all on staging, only awaiting promotion to main, is marked stalled and nudged with nothing left for it to do (526 T61); a session is told of a second long make in its tree and that make proves to be only a child of the one it was already told of (527 T38).
