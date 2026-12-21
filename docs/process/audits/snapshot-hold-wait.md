---
kind: adopted
title: the develop-to-main tier's hold - how long a snapshot a hold ended waits before the row is asked again, and how long a hold may end batches before it is one integrate entry
for: a snapshot batch whose first change a first-pass row holds ends with nothing landed and is formed again, develop unmoved, only after HOLD_RECHECK_S, so the row is reread without a pass every tick of the runner; a hold that has ended batches past HOLD_WAIT_S is ONE integrate repair entry, why hold, and the coordinator's one line, so a held chain is never silent (464 T01; 461 plan D22, "A first-pass hold"; FR-005's kind of bound)
measured: unmeasured
first-audit: the first month of the staged setting's snapshot batches - from l7r-lane/lane.jsonl, each landed line carrying a hold (its since and at), the batches each hold ended, how long each stood before develop moved or the row cleared, and the first-pass seconds of each recheck (its landing's first-pass Phase line in make task-time); from l7r-lane/repairs.jsonl, the integrate entries why hold and how long each stood before it was answered
measurement: none yet. HOLD_RECHECK_S = 300 s and HOLD_WAIT_S = 3600 s are T01's GUESS knobs: a recheck runs the landing's first pass alone, which runs before the gate, so a recheck costs a pass and never a gate - 12 an hour to the bound; an hour is the order of the lane's longest gate attempts and of a landing by hand (461 T152's LANE_HOLD_STALE_S of 1800 s, from the lane's gate attempts of 2026-11-28 at 0.3 to 28.5 minutes)
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="a_hold_is_owed_once_rechecked"
falsifier: HOLD_RECHECK_S - rechecks whose row still refused outnumber those that found it cleared by more than the passes are worth (the first-pass seconds a recheck spent, summed per hold, against the minutes a cleared row waited for its next recheck), or a cleared row waits a recheck's whole interval with the lane idle; HOLD_WAIT_S - integrate entries why hold answered by the hold clearing on its own within minutes of filing (the bound too short), or holds standing for hours, develop unmoved, with no entry and no one acting on the owed line (the bound too long)
threshold: HOLD_RECHECK_S - more than 20 rechecks of one hold that still refused, or a cleared row's wait for its recheck past 5 minutes with the lane idle, twice in a month; HOLD_WAIT_S - more than half the integrate entries why hold cleared on their own within 10 minutes of filing, or any hold standing past 3 hours unfiled (GUESS)
cost: a recheck's first pass in the lane's tree (booked by make task-time to the landing's own Phase lines); a past-the-bound entry's fix-up or the coordinator's reading of its one line
last-audited: never
cadence-days: 30
covers: HOLD_RECHECK_S
covers: HOLD_WAIT_S
---

464 T01, recorded by 464 T08 (`rust/gate/crates/lane_snapshot/src/run/snapshot.rs`: `HOLD_RECHECK_S`, the quiet rule `quiet`, and
`HOLD_WAIT_S`, `ended_by_hold`). Both are GUESS knobs: no record states either figure, so each is a goal and a knob to move, never a
target to defend.

- HOLD_RECHECK_S (300 s): while the last batch a hold ended froze the same `develop` tip and asked its row under this long ago, the
  runner forms no snapshot (the quiet rule, D22 (c)); once `develop` moves the next snapshot forms at once, the interval not waited.
  The first pass is the one reader of whether a row still refuses, so there is no cheaper probe to poll instead. Weighed: no interval
  (a pass every runner tick while a hold stands - the loop D22 (c) exists to stop), and waiting only on `develop` moving (a row that
  clears with `develop` still, a started task finishing on `origin`, would then never be reread).
- HOLD_WAIT_S (3600 s, D22): from the first batch the hold ended (its `since`), past this bound the hold's ONE `integrate` entry,
  `why` `hold`, its `batch` `hold-<the first batch it ended>` so it is filed once, and the coordinator's line; no `eject` line, since
  the held change failed nothing and stays in the chain. Weighed: filing at the first batch a hold ends (most holds are a started
  task the next landing ticks, and would each file a repair no one needs), and never filing (FR-005's silent chain).
