---
kind: adopted
title: a brief reads the lane's and the pool's logs once for all the queues, and looks for a dispatch's end over the moves' lines alone
for: `make builder-brief`, which stands between a free builder's place and its next task
measured: 2026-12-24
measurement: the brief's own functions over the live state up to its tree's take, then the block and the overlap notice (a harness, no tree taken), a busy machine, before and after back to back - for 501 T95 38.2 s of its own processor time before and 7.0 s after, its peak memory 454 MB and 349 MB, the same text; sampled stacks before - `run_held::unended` 39% of the samples, `overlap::overlapping` 28%
command: make rust-test CRATE=rust/gate/crates/task_base ONLY=run_held; make rust-test CRATE=rust/gate/crates/task_tree ONLY=overlapping
falsifier: a hand brief let through beside a run-list builder that works, or an overlap notice that differs from one made of a queue read by itself
threshold: one such brief or notice
cost: nothing kept past the brief
last-audited: 2026-12-24
cadence-days: 30
---

`rust/gate/crates/task_base/src/run_held.rs` (`unended`), `rust/gate/crates/task_tree/src/overlap.rs`,
`rust/gate/crates/task_tree/src/builder_tree/settled.rs`. Every dispatch the lane's log holds was searched against the whole log for its
end; now the asked tasks' dispatches alone are, over the lines of the two moves. The overlap notice read and parsed both logs for each
queue; now once.

In `settled.rs` a path of the clone's own commit is first compared at the two tips, then a change that removes a line is settled before
`staging`'s renames are walked (some 8 s of processor time), and that walk is made once a handout.

DECLINED: `lane_log::tail::enable()` in the brief, which keeps both logs parsed in memory. With the reads above made once it took the same
brief from 7.0 s to 6.0 s and its peak memory from 349 MB to 551 MB, and the container is short of memory. Reopened by a profile of a
brief that shows whole logs parsed several times again.
