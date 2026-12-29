## An ident of its own, out of a decision about one project's part (2026-12-28, F532.T16)

- **Weighed**: which decision of the tooling's owns what holds for any work on hold: `CHECK_RUN_AT_LATEST_STAGE`, `COVERAGE_FLOOR_FULL`,
  `VALIDATION_STOPS_APART`, or an ident of its own.
- **Rejected**: `CHECK_RUN_AT_LATEST_STAGE`: it says at which stage a check runs, and these run at none for a while.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it is one of the checks that leave the code out; the rest would stand outside it.
- **Rejected**: `VALIDATION_STOPS_APART`: it stops a tier for all code, where this leaves some code out of every tier.
- **Taken**: this ident, each rule as `MAP_CHECKS_WAIT_ON_SWITCH` had it, that one keeping its own switch and names; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-29T00-33-23Z/` - 2389 attempt logs since the switch first stood at `off`, 1891 of them with a skip's line.
- **Reopens**: a project that puts a part on hold and needs a rule that this card does not hold.
