---
kind: adopted
title: a performance task's benefit read in minutes a day, a session turn counted as one minute
for: the scheduling policy ranks performance work by the expected benefit its task line carries (461 T220), and an estimate given in turns a day is converted to minutes so turns and minutes rank on one scale
measured: unmeasured
first-audit: over the first two weeks of [benefit: ... turns/day] estimates, the coordinating session's mean wall minutes per turn (its transcript's turn timestamps) against the 1.0 minute this converts at
measurement: none yet; set as a GUESS knob by 461 T220 (2026-11-30)
command: make rust-test CRATE=rust/guard/shared ONLY="builder_queue::policy::benefit"
falsifier: the measured mean minutes per coordinating-session turn off 1.0 by more than half, so a turns estimate outranks or underranks a minutes one it should not
threshold: mean minutes per turn below 0.5 or above 1.5 (GUESS)
cost: none at run time - one multiplication per ranked task's estimate
last-audited: never
cadence-days: 30
covers: MINUTES_PER_TURN
---
`MINUTES_PER_TURN` (1.0, a GUESS) converts a `[benefit: <n> turns/day, <source>]` estimate into minutes a day in
`rust/guard/shared/src/builder_queue/policy/benefit.rs`, so the benefit ranking (461 T220, the GM 2026-11-30: "you are
appropriately prioritizing these efficiency / performance tasks according to how important they are, i.e. how much benefit
they are expected to grant?") compares a task that saves the session turns with one that saves wall minutes. Weighed: ranking
turns and minutes separately (two scales, no order between them); converting by the measured cost of a turn in tokens (a cost,
not a time, while the ranking is by minutes). Written by the session at lane-31's first-pass refusal, 2026-11-30, which named
this constant uncovered.
