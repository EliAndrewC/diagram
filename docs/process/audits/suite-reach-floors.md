---
kind: adopted
title: the check that a hook suite's dependencies are still followed goes red under two floors
for: a change of a shared helper runs every suite that uses it, since a reading of the dependencies that stopped short would skip them unseen
measured: 2026-12-26
measurement: the reading reached 74 and 37 of 82 suites, 90% and 45%; with no helper followed it reached 3 and 2, 4% and 2% (rust/guard/src/suite_tools/deps/check.rs, its comment)
command: l7r-guard deps --check, a step of make static
falsifier: a red though every dependency was followed, because suites were added or a helper was split
threshold: one such red (GUESS); the floor is then set again between the two readings of that day
cost: one step of make static, not timed apart
last-audited: never
cadence-days: 60
covers: WIDEST_FLOOR
covers: LOG_FLOOR
---

`HOOK_SUITES_RUN_BY_CHANGE.derivation_tested`. `WIDEST_FLOOR`, 75, and `LOG_FLOOR`, 33, are percents of the suites: the least that the widest shared helper and
the guards' log library must reach. They are a check's own bounds and hold nothing else. A share and not a count, so that a suite added or
retired alone does not turn it red.
