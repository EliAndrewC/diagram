---
kind: adopted
title: the lane runner's declines - a step that forms no batch while hand-ins wait says why, and wakes the session past a quarter hour
for: a runner that forms no batch with hand-ins waiting says the state that holds it on the lane's log and in make lane, and the session is woken once that state has stood OWED_S, so the GM need not notice a silent stall (477 T314)
measured: 2026-12-09
measurement: on 2026-12-09 the runner (pid 1747620) formed no batch from 14:35:39Z to 15:56:17Z with 18 hand-ins waiting and wrote no reason: 39.3 minutes held by a taking of main in flight (to check-2131's promotion at 15:14:58Z), then six restarts on a moved tool, each step 2.9 to 6.5 minutes from its start line to its rebuild line; the 60-minute heartbeat spoke at 15:35:27Z. A batch otherwise formed 1.5 to 2.4 minutes after the step could; the tier's slowest run that day was 15.4 minutes (check-2130)
command: grep '"utc":"2026-12-09T1[45]' .git/l7r-lane/lane.jsonl | grep -v '"tier":"check"'; make rust-test CRATE=rust/gate/crates/lane_batch ONLY="run::tests::outrun"
falsifier: a declines owed line over a state that ended with a batch formed within five minutes and no act of the session's, more than twice in a week (raise the knob); or a stretch past OWED_S with hand-ins waiting, no batch and no declines line (a declining state the step does not say)
threshold: either, once in a week of develop-to-main landings (GUESS)
cost: at each step's end one read of the lane's log (twice where a state is said); a held tree's step reads the pool's log and the hand-in refs once more
last-audited: never
cadence-days: 30
covers: OWED_S
---

477 T314 (`rust/gate/crates/lane_batch/src/run/declines.rs`, asked at the end of `lane_batch/src/run.rs`'s `step`). OWED_S (900 s) is a
GUESS knob: past one of the correctness tier's slowest runs of the day measured, a wait on the tier is said, where the heartbeat
said it 60 minutes after main last moved. A state is said once (one `declines` line until another state, a clearing or a batch),
its owed line once a state; the runner's clock (`at`) times it, so a test drives it.
