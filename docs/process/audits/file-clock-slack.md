---
kind: adopted
title: a file written up to a tenth of a second before a start's stamp is read as written after it
for: a builder's own report, written just after its start's second turned, is not taken for an earlier builder's, so a builder that has ended is seen to have ended
measured: 2026-12-22
measurement: check-3527 of 2026-12-22 was red in the lane's flow test of a draft report, 257 passed and 1 failed, on this race; with the slack at 0 the test, its report dated a tick before the start, fails the same way each run (499 T43, repair r691). A file's last write is read off the kernel's coarse clock, up to a tick (0.01 s at 100 a second) behind the clock a stamp is cut from; the slack is ten ticks, a GUESS
command: make rust-test CRATE=rust/gate/crates/task_base ONLY="run_held::held_tests"; make rust-test CRATE=rust/gate/crates/lane_flow ONLY="flow::tests::draft"
falsifier: a report or handoff of an earlier builder taken for the next one's, being written less than the slack before its start; or the race seen again with the slack in place
threshold: one of either
cost: one addition at each comparison
last-audited: never
cadence-days: 60
covers: CLOCK_SLACK_S
---

`CLOCK_SLACK_S` (`rust/gate/crates/task_base/src/run_held.rs`, `not_before`) is asked by the seven comparisons of a file's last write with a
log line's stamp that 499 T43 found in the lane's dispatch and watchdog and in `run_held.rs`, and since 2026-12-26 (S1171)
by the brief's search for the handoffs a stopped builder left (`builder_brief/handoffs.rs`), written after those seven. No builder's start follows another's last
write as closely as the slack.
