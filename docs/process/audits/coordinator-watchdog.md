---
kind: adopted
title: the coordinator watchdog - a check every minute that wakes an idle session over work it owes, each wake judged
for: the coordinating session woken when the Stop hooks' conditions hold (an owed item due, a free tree with work offered, a lane dispatch owed, main stalled, open owed items with nothing running) and it has gone quiet, where it otherwise idled for hours (about 15 h from 2026-12-11 ~12:50Z over owed #234)
measured: unmeasured
first-audit: make watchdog-report over the first week of wakes once 477 T398 has landed - the share of judged wakes the session acted on within LANE_WATCHDOG_ACT_S, by condition
measurement: none yet - no watchdog has run on a landed 477 T398
command: make watchdog-report
falsifier: the share of judged wakes the session acted on (an owed item closed, a builder briefed, a filing, or the owed dispatch made) within the window, over a week's wakes
threshold: below 50% of judged wakes correct (GUESS)
cost: one background `make watchdog` of the clone, its check a minute (a few file reads and one handout walk); each wake one turn of the coordinator's context
last-audited: never
cadence-days: 30
covers: ACT_S
covers: ORPHAN_S
---
`rust/gate/crates/lane/src/watchdog.rs` (477 T398, RN-188, the GM's third wake layer) asks the Stop hooks' conditions every
`LANE_WATCHDOG_S` (60 s, a GUESS; the GM asked for every minute) and exits - waking the session - only where one holds and the session's
transcript has been quiet `LANE_WATCHDOG_IDLE_S` (60 s, a GUESS), so it never wakes a session at work. Each wake is recorded, and
`make watchdog-report` (`watchdog/judge.rs`) judges it correct where the session acted within `ACT_S` = 600 s
(`LANE_WATCHDOG_ACT_S`, a GUESS): long enough for a session woken mid-thought to read, decide and file or dispatch, short enough
that an act an hour later is not credited to the wake. A low share says the watchdog wakes the session over conditions it need
not act on - its conditions or bounds then narrowed - or that the window misses how the session answers; the by-condition counts
tell which.

`ORPHAN_S` = 600 s (`LANE_WATCHDOG_ORPHAN_S`, a GUESS; 477 T487, `watchdog/orphan.rs`): a builder tree held this long with no
live builder (no process standing in it, no running agent's brief naming it) is the `orphan` condition, said once a hold. Long
enough to pass the seconds between `make builder-brief` taking a tree and its builder's launch; short against r497's 45 minutes
and more of frozen promotion (observed 2026-12-13, method: 477 T487's task line). Its wakes are judged by condition with the
rest: a low share for `orphan` says a live builder is being read as gone, and the liveness reading, not the ceiling, is mended.
