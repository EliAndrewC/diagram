---
kind: adopted
title: the lane's stop, settle and reply waits
for: a lane stop waits for a killed runner to let go of its lock, a review reply is waited for under the harness's own background bound, and the lane's log lines fall in their run's span
measured: unmeasured
first-audit: the lane log's stop lines over thirty days: each stop's seconds from KILL to the lock's release against 10 s; the reply waits' durations from the event log against 160 s
measurement: none of the five is measured: KILL_WAIT_S 10 s (GUESS, 462 T639: under load a killed runner outlasted a short wait), SETTLE_S 2 s (GUESS: a pid's write, milliseconds unloaded), WAIT 160 s (lane/src/review/reply.rs and reviews/src/reviews/wait_reply.rs: under the 180 s at which the harness moves a foreground call to the background, 464 T86), SLACK 6 s (task_time/book/lane.rs: the lane log's minutes rounded to a tenth), WHY_CHARS 80 (a display bound)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a stop that said `stopped` of a runner still holding its lock, a reply wait moved to the background by the harness, or a lane line booked outside its run
threshold: one of any in thirty days (GUESS)
cost: a stop waits up to KILL_WAIT_S + SETTLE_S; a reply wait holds a builder's turn up to 160 s (booked to `wait loops`, 199.2 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed), of which these are a part)
last-audited: never
cadence-days: 30
covers: KILL_WAIT_S
covers: SETTLE_S
covers: WHY_CHARS
covers: WAIT
covers: SLACK
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. `covers: WAIT` also names two string constants called WAIT (task_time/program.rs's category label, pages/src/runner.rs's printed wait line): the detector reads names, and only the two Durations are knobs.
