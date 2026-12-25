---
kind: adopted
title: a test run's ceiling, and the lane's word on a stalled batch
for: a test program run by the checks - a crate's built test binary, its cargo test, the coverage run's binary - past CEILING (15 minutes, L7R_RUST_CEILING_MS) is killed with every process under it and read red, its last line naming the test threads still running and its record; and make lane-wait says once a live runner's open batch that has written no line for STALL_S (45 minutes, LANE_STALL_S; a resumed batch counted from its runner's start line), naming the batch and its attempt file (461 T107)
measured: 2026-11-28
measurement: 461 T107: the slowest green crate test run in the clone's event logs 757 s (rust/guard/shared, 2026-11-27T05:35Z) and the slowest green cover-run 160 s (rust/gate/crates/land, 2026-11-25); since 2026-11-27T18Z 109 s and 66 s; the two test runs of 24 and 25 minutes in that window were hangs ended by hand (exit 143). The lane's honest attempts ran 0.3 to 28.5 minutes over 15 run lines; batch 461-4's ran 290.5
command: make rust-test CRATE=rust/gate/crates/rustc ONLY=rustc::tests::ceiling && make rust-test CRATE=rust/gate/crates/lane_watch ONLY=wake
falsifier: an honest test run killed at the ceiling (a red whose named threads were making progress), or a stall line for a batch whose attempt was still writing its output
threshold: either, once in a month's use (it reopens the knob)
cost: none on a run inside its bound; past the ceiling one /proc read and one record (64 KiB at most); the wait reads the lane's log (about 56 KB on 2026-11-28) each 5 s poll while the runner lives
last-audited: 2026-11-28
cadence-days: 30
covers: CEILING
covers: STALL_S
---

<!-- PROCESS: COMPILER_RUNS_SUPERVISED.overlong_run_killed -->
461 T107 (`rust/gate/crates/rustc/src/rustc/alive.rs`, `rust/gate/crates/rustc/src/rustc/cover.rs`, `rust/gate/crates/lane_watch/src/wake.rs`):
batch 461-4's gate was held 4 h 51 min (290.5 min, 06:42Z to 11:33Z 2026-11-28), 4 h 33 min of it (16412.4 s) on the lane crate's
coverage test binary with two test threads hung, and neither the lane nor the coordinator learned of it until the GM asked how it was going, the lane idle since 3am (2026-11-28; his words stand in `specs/461-landing-lane/request.md`, "The sketch the GM called "very sensible" (the session's words, 2026-11-27, not his)", its 2026-11-28 note on the hung test). Both knobs are GUESSes chosen by the task's builder: CEILING at 1.2
times the slowest honest crate run, STALL_S at 1.6 times the slowest honest attempt, past the ceiling so a hung test is ended before
the stall line would say it. The kill takes the process tree read from /proc, not a process group of its own: the run shares the
gate's group, which make land-stop's TERM reaches.
