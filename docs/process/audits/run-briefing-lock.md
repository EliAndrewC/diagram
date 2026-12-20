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
covers: TURN_WAIT_S
---
477 T611 (`rust/gate/crates/task/src/builder_brief/run_held.rs`). The runner holds a `flock` on `l7r-lane/agents/briefing/<feature>-<task>.lock` from before its brief to after its dispatch line (`dispatch/run.rs`'s `next`, `run/resume.rs`'s `again`); a hand brief of that task is refused while another process holds it, and the runner's own brief (a child of the holder) passes. A lock dies with its holder, so a killed runner holds nothing. Weighed: an environment variable marking the runner's brief, declined because a hand could set it; reading the lane's log for a "briefing" line, declined because a dead runner's line would need its own expiry.

494 T49 (`run_held::turn`): a release of the task's tree, `make pool-hold` and `make run-stop` take the same lock, because 496 T21's
tree was freed by hand twelve seconds after the runner had briefed it again there (2026-12-19). `TURN_WAIT_S` = 120 s, a GUESS with
no measurement of its own, is how long each waits for a brief under way: r621's two took 15 s and 12 s from brief to launch
(2026-12-18). Past it a release and a stop refuse, nothing done; a hold is written all the same. What would show it wrong: a
`nothing freed` or `not stopped` refusal naming a brief that then finished.

494 T78 (`run_held::stamped`): each command that takes the lock writes its pid and its name in it, and both refusals (a hand brief's, a
release's or a stop's) name that command. Before, a hand brief refused during a release said the lane's runner was briefing the task and
that a builder of it would start, so its reader waited for a builder that never came. Only the runner's own brief keeps those words;
any other holder is soon done, so the refusal says to run the command again once it ends.
