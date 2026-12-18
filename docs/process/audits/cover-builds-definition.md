---
kind: adopted
title: what make cover-builds counts as a workspace coverage build
for: 470 T48's owed step-up of the builders from 4 to 5 is decided from one counted answer (make cover-builds), not two agents' readings of the same window (6 and 0 on 2026-12-02)
measured: 2026-12-02
measurement: docs/records/measurements/2026-12-02/470-t51-cover-jobs/results.md - a workspace build is a cover-build Phase line of 10 or more crates (cover.rs build()'s own line for a workspace build) and 20 or more compiled (a build that recompiled only a few crates is a crate's build, not the workspace's); cover_builds.py counted the window by that definition, and 470 T73 promoted it to rust/gate/crates/measure_lane/src/measure/cover_builds.rs unchanged
command: make cover-builds [SINCE=<ISO UTC>] [UNTIL=<ISO UTC>]; make rust-test CRATE=rust/gate/crates/measure_lane ONLY="measure::cover_builds"
falsifier: a workspace coverage build the lane's log shows (its gate's cover step over the workspace) that make cover-builds does not count, or a crate's build it counts as one
threshold: one such build miscounted (GUESS) moves MIN_CRATES or MIN_COMPILED to the line that separates them
cost: none booked of its own: a read-only report run by hand, a few seconds over the event logs
last-audited: 2026-12-03
cadence-days: 30
covers: MIN_CRATES
covers: MIN_COMPILED
---
The two numbers are a measurement's definition, not a tuned knob: they separate the workspace coverage build T48 changed from the
per-crate coverage builds a builder's or a fix-up's checks run, so the count T48's step-up waits on reads the one kind of build.
