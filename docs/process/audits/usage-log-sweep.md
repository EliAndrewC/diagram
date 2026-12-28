---
kind: adopted
title: the sampler writes a task's work after its hand-in to the usage log
for: the GM can see what a task's builder report and close-out cost, which the line written at the hand-in misses, with no agent asked
measured: 2026-12-19
measurement: one sweep over a copy of the real log and this machine's own transcripts took 2.5 s, at most once every 300 s, so under 1% of the sampler's time (one run in a debug build, other builders at work); 494 T49's filled hand-in line (70 turns) and `after` line (14) sum to the 84 turns and 11,469,334 tokens a separate Python count gave
command: make rust-test CRATE="rust/gate/crates/measure_usage rust/gate/crates/measure_sampler"; grep -c '"after"' "$(git rev-parse --path-format=absolute --git-common-dir)/l7r-events/usage/usage.jsonl"
falsifier: a sample the sampler takes late because a sweep held it, or a landed task whose report is in no `after` line though its transcript stands
threshold: a sweep over 10 s (GUESS: one sample interval), or one task with no `after` line two days after its hand-in
cost: the sampler's own process, beside its samples (docs/process/audits/memory-sampler.md); no task's minutes and no tokens
last-audited: never
cadence-days: 30
covers: SWEEP_LOCK_S
covers: SWEEP_S
---

<!-- PROCESS: TASK_USAGE_LOGGED.later_work_its_own_line -->
494 T87 (`rust/gate/crates/measure_usage/src/measure/usage_log/after.rs`). No hook runs when a builder or a close-out ends, so the
process that already runs beside them, the sampler, looks for what came after each hand-in.

`SWEEP_S`, two days, is a GUESS: a close-out starts within hours of its hand-in, and `make usage-fill` writes what comes later. It
also bounds which transcripts a sweep opens, the larger part of its time. `SWEEP_LOCK_S`, one second, is a GUESS: a process just
forked can hold a copy of the lock for an instant, and a sweep that waits longer would hold up the next sample. Weighed and not
taken: an `after` line written by the next hand-in, which would leave the last task of a quiet day with none.

Since 494 T84 a sweep also writes the line of each finished hour it finds none for (`usage_log/sources.rs`), two days back: one read an
hour of the transcripts written since that hour began. The first sweep after a stop reads every hour missed at once; its time was
not measured. `make usage-fill` writes the hours before, and run first it leaves the sweep none to catch up on.

Since S2351 a sweep also writes each hand-in's line whole, from the same reading as its `after` line, and lists the transcripts written since that
task's first brief. The hand-in did that reading before, so the machine does less in all: one reading a task where there were two.
