---
kind: adopted
title: the restart review - a fresh agent, not a count, decides each restart of a run-list task past the runner's own two
for: a run-list task nearly done is finished without waiting on the session, and one going nowhere stops on a reason read from its attempts (489 T98, the GM 2026-12-18)
measured: unmeasured
first-audit: make restart-reviews once 10 reviews are recorded - the share of verdicts overridden, the reviews with no verdict, and, of the tasks a CONTINUE restarted, how many handed in
measurement: none of a live review. The case it answers: 494 T35 stopped at the count of two on 2026-12-18T21:35:33Z and went to the session (the lane's log, its `owed` line of that moment)
command: make restart-reviews
falsifier: a quarter or more of the verdicts overridden, or half or more of the tasks a CONTINUE restarted stopping again with nothing handed in, or a review ended at its bound (REVIEW_S too short)
threshold: a quarter; half; one (each a GUESS)
cost: one Opus agent at high effort for each stop past the second, reading one bundle and a diff; the runner's sweep does not wait on it
last-audited: never
cadence-days: 30
covers: .claude/agents/restart-review.md
covers: REVIEW_S
---

The count of two could not tell a task nearly done from one going nowhere. Weighed beside it: the session deciding each further
restart (a wake and a read of every attempt), and an arbiter between the session and the reviewer (the session's override, its
reason recorded, already settles a disagreement). `docs/process/POOL_TREES_KEPT_BUSY/history.md` holds the full weighing.

REVIEW_S (1,800 s, GUESS knob `LANE_RESTART_REVIEW_S`) bounds one review: several times what reading a handful of reports and one
diff should take. A review past it is ended and counts as no verdict, which wakes the session and never restarts the task.
