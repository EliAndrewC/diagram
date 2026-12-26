---
kind: adopted
title: the hourly step-back, switched off and still in the code
for: a look from outside at each hour a session worked on one feature; suspended by the GM on 2026-10-21, its deletion now his to answer
measured: 2026-12-25
measurement: 77 hours ruled from 2026-10-13 to 2026-10-21, 5 of them change-route; 50 asked for a tooling fix, 11 of those to the step-back itself; none ruled since (specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1647-step-back-salvage/results.md)
command: bash specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1647-step-back-salvage/count.sh
falsifier: the process reviewer's design needs a part this entry calls not worth keeping
threshold: one such part named in that design
cost: one short process at each agent dispatch and gate, and 3,000 lines of code and tests that nothing uses but make fix-yield's reader
last-audited: 2026-12-25
cadence-days: 30
covers: rust/gate/crates/review_owed/src/reviews/checkpoint.rs
covers: rust/gate/crates/measure_session/src/measure/stepback_bundle.rs
---

Measured by S1647 on the GM's words of 2026-11-26 (RN-002: "delete it completely if it's still there, or if there is anything worth
salvaging, then we can decide whether it gets adapted into this new thing").

- **Recommended**: delete it. Two things are worth taking for the process reviewer: `words.rs` with its session gathering, which git keeps
  at `9ef2403ec2`, and the bar a fix must meet, which moves to `.claude/agents/round-arbiter.md`.
- **Not decided**: the deletion is S1651, held until the GM answers. The question, and what goes and what stays, are in the record's
  `specs/open/standalone-tasks/measurements/2026-12-25/standalone-s1647-step-back-salvage/results.md`.
- **Would change the recommendation**: a process reviewer designed to stop a session each hour.
