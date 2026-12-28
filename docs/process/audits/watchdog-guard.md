---
kind: adopted
title: the watchdog's guard - a second waiter that wakes the session where no watchdog runs
for: the coordinating session told within minutes that its watchdog is down, whatever the reason; on 2026-12-24 a stop made to take up new code left it off until the GM asked
measured: 2026-12-24
measurement: 569 gaps from a `wake` to the next `start` in the week to 2026-12-24 - 109 past 3 minutes, 57 past 5, 18 past 10 - so after a wake the bound counts from the session's last write
command: cat <git common dir>/l7r-lane/watchdog-guard.jsonl
falsifier: the watchdog down past 3 minutes with no line of the guard's while the session lived; or guard lines said over a turn at work, whose end started the watchdog
threshold: one of the first; more than two a day of the second (GUESS)
cost: one waiting process a session (about 12 MB with its two shells) and one try of a lock a minute; each line one turn of the coordinator's context
last-audited: 2026-12-24
cadence-days: 14
covers: POLL_S
covers: DOWN_S
covers: AGAIN_S
covers: QUIET_MIN
covers: QUIET_MOST_MIN
covers: HAND_S
covers: LAST_S
covers: WAIT_S
---
`rust/guard/shared/lane/src/lane_wake/watchdog/guard.rs`. `DOWN_S` = 180 s (`L7R_WATCHDOG_GUARD_S`), `AGAIN_S` = 600 s
(`L7R_WATCHDOG_GUARD_AGAIN_S`), `QUIET_MIN` = 10 and `QUIET_MOST_MIN` = 120 minutes (`make watchdog-stop FOR=`) are the coordinating
session's figures for the GM's ask, and `POLL_S` = 60 s (`L7R_WATCHDOG_GUARD_POLL_S`) is the watchdog's own step: all GUESSES. `WAIT_S` =
90 s (a GUESS, `lane_watch`'s `watchdog/restart.rs`) is how long `make watchdog-restart` waits for the new watchdog: a step of 5 s, a
check it may be in the middle of, and the launcher's look at the kept tools. Restarts reported as failed that came up later say it is
too short. `HAND_S` = 6 h (`L7R_WATCHDOG_GUARD_HAND_S`), the age from which a guard gives way to a Stop's, and `LAST_S` = 23 h
(`L7R_WATCHDOG_GUARD_LAST_S`), at which it wakes the session to be replaced, are GUESSES (S1993) that stand under the hook entry's
`timeout` of 24 h. A stop with the GM's words (`WORDS=`) is quiet past its minutes while the scheduler is off and nothing waits, the lane asked
once each `AGAIN_S` (S2126). A line of the log with `aged` is one such wake. The watchdog's `guard-gone` wakes ask no act that `make watchdog-report` can see, so its share for them is a floor.
