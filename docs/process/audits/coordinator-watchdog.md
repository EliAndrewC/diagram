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
covers: TIER_RED_S
covers: HAND_IN_S
covers: QUEUED_S
covers: AGAIN_S
covers: MEMORY_S
covers: STILL_S
covers: FREE_S
covers: SLOW_X
covers: UNMOVED_S
covers: DEVELOP_S
covers: STUCK_S
covers: MEDIAN_N
covers: MEDIAN_MIN
covers: DOWN_S
covers: HANDOVER_S
covers: LINE_S
covers: PRIORITY_S
covers: GAP_S
covers: BEHIND_S
covers: BUILDS_N
covers: BUILDS_S
covers: TAIL
covers: BACK_S
covers: LATE_S
covers: LAG_S
covers: JOIN_S
covers: CLIMB_MIN
---
`rust/gate/crates/lane_watch/src/watchdog.rs` (477 T398, RN-188, the GM's third wake layer) asks the Stop hooks' conditions every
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

`SLOW_X` = 3, `MEDIAN_N` = 10, `MEDIAN_MIN` = 3 and `UNMOVED_S` = 3600 s (`LANE_WATCHDOG_SLOW_X`, `LANE_WATCHDOG_UNMOVED_S`; all
GUESSES; 501 T34, `watchdog/progress.rs`, the GM 2026-12-21: the watchdog saw liveness, not progress): a promotion check or a
validation batch running past three times the median of its tier's last ten green first runs (none under three runs) is the
`slow-run` condition, and `develop` or `origin/main` unmoved an hour with commits waiting for it the `develop-unmoved` or
`main-unmoved` one. Green first runs because the median of all ten last ends was 38.35 minutes by check-3485, its red runs and
bisection re-runs inflating it, so three times it would not have said check-3485's 75 minutes; its green first runs' median was
5.35 minutes (measured 2026-12-21 (the lane's log read by python)). Judged by condition with the rest: a low share for `slow-run`
says the multiple is too tight for the tier's spread, and the multiple, not the median's form, is moved first.

`DEVELOP_S` = 1800 s and `STUCK_S` = 1800 s (`LANE_WATCHDOG_DEVELOP_S`, `LANE_WATCHDOG_STUCK_S`; GUESSES; S2497,
`watchdog/progress/stuck.rs`): `develop` no longer has the hour of `UNMOVED_S`, which is `origin/main`'s alone. A standstill of it goes to one
helper at the first and wakes the session (`develop-stuck`) the second later. Judged by the `looks` trigger S2497 of
`docs/process/COORDINATOR_KEPT_AWAKE/ident.json`: wakes soon followed by a move say that `STUCK_S` is short.

`STILL_S` = 1200 s (`LANE_WATCHDOG_STILL_S`, a GUESS; 489 T78, `watchdog/still.rs`): a command of any session's Bash tool under the
checkout whose process tree has spent no CPU, written no output and started or ended no process this long is the `still` condition,
said once and then each `AGAIN_S`. Past a foreground wait's 170 s; a wait for a build slot writes a line each minute, so is not
still; short against the hour and a half a hung `find` stood on 2026-12-18 (observed, method: 489 T78's task line). Its wakes are
judged by condition with the rest, but ending a command is no act the judgment reads, so its share is a floor.

`FREE_S` = 600 s (`LANE_RUN_FREE_S`, a GUESS; 497 T16, `lane_dispatch`'s `dispatch/run/refused.rs`, read by `watchdog/pick.rs`): where the
lane's runner hands out the run list, how long it has to fill a free tree before the `pick` condition holds, said once for that tree
and then each `AGAIN_S`; and how long one task must have been refused before the lane writes its line. Read from a week's log,
2026-12-13T08:20Z to 2026-12-20T08:20Z (measured 2026-12-20, `jq` over `builder-pool.log` and `watchdog.jsonl`): 538 of 844 gaps
between two builders of one tree ended within it, and 85 of 94 wakes naming a pick were followed by a tree taken within it. Too short
if `pick` wakes again precede the runner's own brief by a minute or two; too long if a tree stands free past it with work ready and
the session learns of it some other way.

`TIER_RED_S` = 1200 s, `HAND_IN_S` = 3600 s, `QUEUED_S` = 1800 s and `AGAIN_S` = 3600 s (`LANE_WATCHDOG_TIER_RED_S`,
`LANE_WATCHDOG_HAND_IN_S`, `LANE_WATCHDOG_QUEUED_S`, `LANE_WATCHDOG_AGAIN_S`, each a GUESS; 477 T617, `watchdog/stall.rs`): the
correctness tier red with nothing ejected and no repair filed (`tier-red`), the oldest hand-in waiting on the lane
(`hand-in-waited`) and validation queued with no batch open and `origin/main` unmoved (`queued-unmoved`) are conditions past those
bounds, said once and then again each `AGAIN_S` the stall stands - the `orphan` condition's repeat too. The bounds are the task
line's own (the 2026-12-16 red tier stood about two hours, 11:00Z to 13:00Z, unsaid); `MEMORY_S` = 600 s (a GUESS) is how recent a
handout's memory refusal must be to be named beside `queued-unmoved`. Their wakes are judged by condition with the rest: a low
share for one says its bound is too short, or it fires on a stall the session cannot act on.

`DOWN_S` = 600 s (CONVENTION, 502 T36's task line: "down over 10 min") and `HANDOVER_S` = 30 s (a GUESS): the watchdog itself was down
from 2026-12-21T13:35Z to 12-22T18:25Z with the lane running, and nothing said so. Past `DOWN_S` with a runner of the lane alive the
stall watchdog says it is down, then hourly, and starts a stand-in, whose findings are owed lines. It is down by design in the turn after
a wake: 16 of 725 such gaps ran past ten minutes (2026-12-13 to 12-22, method: `l7r-lane/watchdog.jsonl`, each `wake` to the next
`start`), so a long turn is said about twice a day at most; many more than that says the bound is too short. `HANDOVER_S` is how long
a session's own watchdog waits for the stand-in's lock: several of the stand-in's 5 s polls and one of its checks. Starts refused
over a stand-in still holding it say it is too short.

`LINE_S` = 600 s (`LANE_WATCHDOG_LINE_S`), `PRIORITY_S` = 3600 s (`LANE_WATCHDOG_PRIORITY_S`) and
`GAP_S` = 300 s (511 T21, `watchdog/line.rs`): the status line's own faults, each said once. `LINE_S` is the task line's
figure for builders past their count (`over-count`) and an empty tree (`tree-empty`), and a GUESS for a stage with no process or
switched off (`stage-idle`); `PRIORITY_S` (`priority-unmoved`) is the task line's;
`GAP_S`, the most time between two checks that counts as watched, is a GUESS.
None is measured: on 2026-12-22 such faults stood for hours unsaid (observed, method: the GM's words in 511's `request.md`). Their
wakes are judged by condition with the rest: a low share for one says its bound is too short, or that the line was right.

`BEHIND_S` = 43200 s (`LANE_WATCHDOG_BEHIND_S`), `BUILDS_N` = 3 binaries (`LANE_WATCHDOG_BUILDS`), `BUILDS_S` = 3600 s and `TAIL` =
256 KB (`watchdog/stray.rs`), all GUESSES: how long a launcher's tree may lack `develop`'s commits (`launcher-behind`), and how many
tools an hour built for a source tree nobody owns are said (`stray-builds`), read from the last `TAIL` bytes of the asks' log. The
builder they were written for stood in a tree three days back and made 6 to 21 binaries an hour (counted 2026-12-24 in
`~/.cache/l7r-tools/store/asks.log`). A low share for `launcher-behind` says a tree's owner is not being recognized, and that reading,
not the hours, is mended.

The bounds of three later conditions, all GUESSES but `LAG_S` (S2255). A slow hook (`watchdog/hooks.rs`): `BACK_S` = 3600 s is how far back a check reads, and
`LATE_S` = 60 s how long after a guard's row the harness may write that hook's time. A stall of the machine (`hooks/stall.rs`): `LAG_S` =
10 s is about the time between two samples of the memory, and `JOIN_S` = 30 s joins slow runs to one stall. A crate compiled twice
(`twice/live.rs`): its own `BACK_S` is 4 hours, and a longer run is counted short. A usual time that climbs (`progress/climb.rs`):
`CLIMB_MIN` = 2 minutes is the least a median must have grown by, most of promotion's runs taking under one. A low share for `slow-hook` or a
stall told as several says the first four are wrong; a climb the session finds by hand, under two minutes, says the last one is.
