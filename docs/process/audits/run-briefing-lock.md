---
kind: adopted
title: the runner's briefing lock and its wait
for: a hand brief of a task the lane's runner is briefing is refused until the runner's dispatch line is written, so no second builder starts in the tree that brief takes
measured: 2026-12-16
measurement: the gap it closes, measured 2026-12-16 from builder-pool.log's brief lines and the builder's output file's stamp: the runner's brief of 485 T126 took b2 at 08:44:26Z, the session's hand brief logged its own at 08:44:28Z, and the runner's builder started ~08:44:47Z, its dispatch line written after. BRIEFING_WAIT_S 5 s (GUESS) is how long the runner waits for a briefing lock held by a hand brief's one look (`flock -n`, milliseconds), carrying no measurement of its own
command: make rust-test CRATE=rust/gate/crates/task ONLY="builder_brief::tests::runner builder_brief::run_held"; make rust-test CRATE=rust/gate/crates/lane_dispatch ONLY="dispatch::run"
falsifier: a run-list brief whose lock wait ran out (its brief taken unlocked), or a hand brief refused on a lock no live runner held
threshold: one in thirty days (GUESS)
cost: no wait in the ordinary case (the lock is free); at most BRIEFING_WAIT_S of the runner's sweep where a hand brief's look holds it
last-audited: never
cadence-days: 30
covers: BRIEFING_WAIT_S
---
477 T611 (`rust/gate/crates/task/src/builder_brief/run_held.rs`). The runner holds a `flock` on `l7r-lane/agents/briefing/<feature>-<task>.lock` from before its brief to after its dispatch line (`dispatch/run.rs`'s `next`, `run/resume.rs`'s `again`); a hand brief of that task is refused while another process holds it, and the runner's own brief (a child of the holder) passes. A lock dies with its holder, so a killed runner holds nothing. Weighed: an environment variable marking the runner's brief, declined because a hand could set it; reading the lane's log for a "briefing" line, declined because a dead runner's line would need its own expiry.
