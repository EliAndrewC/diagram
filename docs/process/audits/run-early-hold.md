---
kind: adopted
title: a run-list task its builder found too early held off till its reason can have changed
for: a run-list task whose builder stopped before building (too early, waiting on a task or a repair) is not briefed again until the time its report names has passed, the task or repair it names has landed, or, naming neither, EARLY_S has passed - so no tree and no builder start is spent on a task its last builder just found unready (499 T73)
measured: unmeasured
first-audit: over the 14 days after 499 T73 lands, count the run-list tasks briefed again within EARLY_S of a `run-early` move of their own, and the reports of those briefs that stop before building again, from the lane's log and l7r-reports/
measurement: before it: on 2026-12-21 the runner briefed 499 T63 three times between 02:07Z and 02:15Z, each builder stopping before building for the same reason (499 T63's report and task line); 499 T65 was briefed about 28 minutes after T56 landed for a measurement of the working day after it (499 T65's report)
command: grep '"run-early"' /diagram/.git/l7r-lane/lane.jsonl; grep -l 'stopped before building' /diagram/.git/l7r-reports/*.md
falsifier: a task held off by a `run-early` move whose reason had already changed (its time passed, its task or repair landed) is passed over for more than a poll, or a task held off for EARLY_S alone is briefed again past it and stops before building again for the same reason
threshold: any such hold kept past its lift by more than the ranking's next read; for EARLY_S, more than 1 in 3 of the re-briefs past it stopping again for the same reason (GUESS)
cost: one scan of the lane log's `run-early` lines a ranking, inside the one reading the pool-idle Stop already parses; one `repairs::open` read only where a hold names a repair
last-audited: never
cadence-days: 30
covers: EARLY_S
---

499 T73 (the task line: "a report's 'stopped before building' with its reason should hold the task off the run list until that
reason can have changed (a not-before time or the named task landing), shown by make builder-next as passed over and why").
The runner writes a `run-early` move from the report's STATE (`dispatch/run/early.rs` of the `lane_dispatch` crate) and the
ranking passes the task over (`policy/early.rs` of the `queue` crate). `EARLY_S` is a GUESS knob of four hours, used only when the
report names no time and no task or repair: long beside the 2 to 7 minutes 499 T63's briefs came apart, short beside the day
499 T63 and T65 each waited on. Weighed and not built: keeping the hold in the runner's own back-off (`held_back`), which
`make builder-next` would not have said as passed over.
