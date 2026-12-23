---
kind: adopted
title: the owed list's hold interval - a Stop held over an open owed item once an hour
for: a one-off the session put off is done when its trigger comes, without a hold on every turn of a long wait
measured: unmeasured
first-audit: a week of the guard log's `owed` rows - items owed, closed, and `owed-open` holds - read with `make audit` and `make guard-log GUARD=owed`
measurement: none yet; seeded from 2026-11-28, when three deferred one-offs were dropped or left open across landing gates of about an hour (specs/461-landing-lane/request.md, "a promise to do something differently is checked for whether it deserves tooling")
command: make guard-log GUARD=owed
falsifier: the `owed-open` holds on items whose trigger had not come outnumber the items closed after a hold, or items stand open for hours with no hold
threshold: more than half of `owed-open` holds answered with no `make owed-done` within the interval (GUESS)
cost: the coordinating session's turns (make task-time books a held Stop to the task in hand)
last-audited: never
cadence-days: 14
covers: HOLD_MINUTES
covers: WAIT_MINUTES
covers: UTC_OFFSET_HOURS
---
The Stop hook cannot know that an owed item's trigger has come ("after the landing", "once r9 lands"), so it holds a Stop over an
open item only when the item was written, or last named by a held Stop, `HOLD_MINUTES` (60, a GUESS; `L7R_OWED_HOLD_MINUTES`
overrides) or more ago: once an item an interval, never every Stop of a wait. Weighed: holding every Stop while any item is open
(a loop through a long landing), and never holding, only listing (what the hand-made owed file of 2026-11-28 17:37Z was: "only as
good as my reading it"). An hour is the order of that day's landing gates. Code: `rust/guard/questions/src/guards/escalation_hooks/owed.rs`.

`WAIT_MINUTES` (10, a GUESS; `L7R_PROMISE_WAIT_MINUTES` overrides) is how long a Stop passes for an `escalation-check` that is out
over an open standing promise before the check is taken as lost (killed, no SubagentStop) and the Stop is held again, saying it did
not return. Measured 2026-11-28 over the session's 76 escalation-check runs, each agent transcript's first to last record: median
32 s, 90th percentile 65 s, longest 110 s; ten minutes is five times the longest. Falsifier: a `check-not-back` hold (`make
guard-log GUARD=promise`) on a check that then returned. Weighed: no limit (the build half's first form: a lost check passed every
Stop for ever).

`UTC_OFFSET_HOURS` (-5, a CONVENTION: the GM's standard time, America/New_York; `L7R_OWED_UTC_OFFSET_HOURS` overrides) is the clock
a date-only `when` is read on (468 T142): item #140's `2026-12-04` held a Stop at 2026-12-04T04:08:25Z, 23:08 on the 3rd by the
GM's clock, five hours before his day began. Standard time all year, so under daylight time an item comes due an hour late, never
early. Falsifier: an `owed-open` hold the GM calls early or late by his own date (`make guard-log GUARD=owed`). Weighed: UTC (the
early hold above) and the system's local zone (a container's is UTC).
