---
kind: adopted
title: a build half's code goes onto staging at its own hand-in, its task left open for its closing half
for: a green fix built as a build half reaches main without waiting for a second builder
measured: 2026-12-25
first-audit: 2027-01-08, or once 10 build halves have been handed in so, whichever comes first
measurement: the done lines of the pool's log
command: grep '"done"' "$(git rev-parse --git-common-dir)/builder-pool.log" | grep '"base":"start"' | tail -1
falsifier: build halves ejected by a tier for a fault their closing half was to mend
threshold: 2 in the first 10 (GUESS)
cost: one more hand-in for the lane to promote, for a task built in two halves
last-audited: 2026-12-25
cadence-days: 30
covers: PLAN_REVIEWED_BEFORE_TICK.build_half_later, BUILDER_SCHEDULING_POLICY.closing_half_ahead
---
Until S1717 a build half's commit stood on its task branch alone until its closing half handed in. From 2026-11-29 to 2026-12-25, 78 were
handed in so. For the 61 whose task has a later hand-in under the same name, the wait was 30 minutes at the median, 832 at the ninetieth
percentile and 6,301 at the longest; 17 waited over an hour (the pool's log, each `done` line of base `start` with the next of its task).

The five with no later hand-in lost nothing: 464 T03, 524 T20, 524 T23 and S1588 are on `staging` by commits of the same subjects, and
461 T248 is ticked (lane-53).

THE LOOK: the command prints the last build half kept off `staging`; one later than this change's landing means that the rule does not
hold. The falsifier is read from the lane's `eject` lines that name a build half's commit.
