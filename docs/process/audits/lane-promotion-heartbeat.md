---
kind: adopted
title: the promotion's heartbeat - a repair no builder holds wakes the session
for: an open repair no builder's tree holds wakes the coordinator through make lane-wait and the prompt hook, so the GM need not notice it (477 T104)
measured: 2026-12-07
measurement: of the tier's 1,725 run lines in l7r-lane/lane.jsonl (2026-11-29 to 2026-12-07) a snapshot ran a median 1.2 minutes, 10.4 at the 95th percentile, 78.5 the longest; of 280 repair entries briefed (repairs.jsonl against builder-pool.log's brief lines, 2026-11-26 to 2026-12-07) the brief came a median 1 minute after the filing, 11 at the 90th percentile, 1,836 the longest. The freeze the task names: no snapshot from check-1636 (13:51:05Z) to check-1637 (15:00:52Z) 2026-12-07, 26 stop/start pairs of the tier's runner between; r329 filed 14:05:26Z, briefable by no route (477 T108)
command: grep '"tier":"check"' .git/l7r-lane/lane.jsonl | grep '"event":"run"' | grep -o '"minutes":[0-9.]*' | cut -d: -f2 | sort -n; make rust-test CRATE=rust/gate/crates/lane_watch ONLY="wake::promotion"
falsifier: an unheld line over a repair briefed within ten minutes of it, more than twice in a week (raise the knob); or an unheld repair past an hour with no line (the reading is wrong)
threshold: either, once in a week of develop-to-main landings (GUESS)
cost: at each poll of make lane-wait with nothing stranded and no heartbeat owed, the lane's log kept whole (one clone of the parsed lines); at most once a minute repairs::offer over the pool's held trees (the lane's and pool's logs read, some git)
last-audited: never
cadence-days: 30
covers: UNHELD_S
covers: ASK_S
---

477 T104 (`rust/gate/crates/lane_watch/src/wake/promotion.rs`, asked by `rust/gate/crates/lane_watch/src/wake.rs` after the heartbeat).
FROZEN_S (`LANE_TIER_FROZEN_S`, 30 minutes) and UNHELD_S (`LANE_REPAIR_UNHELD_S`, 15) are GUESS knobs, the first three times the measured
95th percentile of a snapshot's run; the 2026-12-07 freeze would have been said at 14:21Z.
ASK_S (60 s, a GUESS) bounds how often the open repairs are read: a repair waits its UNHELD_S anyway. The freeze's clock is the
later of the tier's last snapshot and the oldest waiting change's commit time (the heartbeat's 468 T145 reading: a wake early, never
one missed), said once a ceiling; an unheld repair is said once a stall, the lane runner's own repairs left to the runner's own wake.

501 T71 (2026-12-23): a repair whose tree is held with no builder in it is said too, the clock runs from the last sign of a builder on the
repair, and UNHELD_S went from 30 to 15 minutes. Of the 193 repairs filed since 2026-12-14, the first brief or the end came a median 1.3
minutes after the filing; 21 waited 15 minutes or more, 9 waited 30 (`repairs.jsonl` against `builder-pool.log`). Asked for by
`docs/records/measurements/2026-12-22/501-t58-repair-minutes/results.md`, whose seven repairs stood 1,073 minutes with no builder.

2026-12-24: the frozen tier's line and FROZEN_S are gone, and the paragraph of 477 T104 above stands as history of them. Its clock began
at the last snapshot's start, so a batch's testing counted as a freeze. The watchdog says it instead, on a clock of its own
(`COORDINATOR_KEPT_AWAKE.promotion_idle`, `rust/gate/crates/lane_watch/src/watchdog/idle.rs`).
