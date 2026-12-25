---
kind: adopted
title: the watchdog counts what a run compiled twice and wakes the session on it, and the wake stays open until it is answered with a cause
for: a run that wastes its time is looked at while it runs, and is not put down to a big change without a look, as check-4027 was
measured: 2026-12-25
measurement: the build rows since 2026-12-24T00Z by the rule of twice.rs: check-4024 9.1 minutes compiled twice, 4025 15.7, 4026 15.7, 4027 26.5 (five minutes passed 16.0 minutes after its start); check-4019 and 4022 none; four builder's checks in b2 17.8 to 29.3
command: make watchdog-report
falsifier: more than half of the first ten flags marked false-alarm; or misses that outnumber the flags marked right, which means the count looks at the wrong thing
threshold: half of ten flags (GUESS); then the same shares over the flags since the last look
cost: one read of the event logs' last 4 hours a minute, in the watchdog's child (0.035 s for 32 MB and 10 MB of memory, measured 2026-12-25); one wake a flag, and one each 10 minutes it stands unanswered
last-audited: never
cadence-days: 30
covers: TWICE_S
covers: FRESH_S
covers: DUE
covers: ONE_OFF_X
---

S1639. Code: `rust/gate/crates/lane_watch/src/watchdog/twice.rs` and `flag.rs`. The rules are `compiled_twice_said` and
`slow_run_answered` of COORDINATOR_KEPT_AWAKE. Each look moves the bar or the questions, looser or stricter, by the two counts, and
writes here what it moved. The first is at the tenth flag, which the watchdog says; a later one goes by the cadence above.
