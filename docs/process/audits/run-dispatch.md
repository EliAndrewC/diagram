---
kind: adopted
title: the run list's builders started by the lane's runner
for: at run-dispatch=runner the lane's runner briefs the run list's next task into a freed pool tree and starts its builder headless, waking the coordinating session only where the builder's report owes it something, its brief is refused, or the run list is ticked whole on develop and again on origin/main (477 T416, the GM's RN-191) - so the coordinator is not woken for routine builder ends
measured: 2026-12-13
measurement: interim, 2.34 h into the trial (docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/results.md): 19 coordinator wakes, 8.1 an hour, against 151 over 15.23 h, 9.9 an hour, on 2026-12-12; 9 run-list dispatches, 6 ends of which 4 owed nothing and woke nobody, 1 refusal; no run-list task yet on origin/main, so wakes per task landed is T459's
command: A=<ISO UTC> B=<ISO UTC> bash docs/records/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh (T458: make measure wakes)
falsifier: once the run list lands, the coordinator's wakes per task ticked on origin/main are no fewer than 2026-12-12's 3.6 (42 tasks; T416's own count 34, 4.4), or a run-list builder's end owing the session something goes unwoken
threshold: wakes per task on main not below 3.6 over the trial's run list (GUESS)
cost: none measured to the session; the runner's sweep after every lane step, and a headless builder's start (the fix-up builder's own path)
last-audited: 2026-12-13
cadence-days: 30
covers: run-dispatch
covers: RETRY_S
---

477 T416 built the knob (default `session`); the GM set it to `runner` at 2026-12-13T03:48:44Z (RN-191: "is it just better to not
have that stuff report to you unless you are specifically waiting ... notified when they have all landed on develop or when they
have all landed on main", quoted in T416's plan section). 477 T421 measured it at 2.34 h; T459 measures the rest once the run list
of 2026-12-13T04:52:52Z is on origin/main, T460 mends the owed line's dropped report items.

477 T453 (2026-12-13): a refused run-list brief is held back `RETRY_S` (60 s, GUESS knob `LANE_RUN_RETRY_S`, unmeasured) or until
`staging` or the coordinator's `HEAD` moves, then briefed again; only its first refusal under a list wakes. Its cost is one `make
builder-brief` a refused task a minute while its cause stands; weighed against 477 T446's refusal at 04:39:29Z that was never retried
and 483 T59's list set again three times (10:43Z, 10:46Z, 10:51Z) to retry it, observed 2026-12-13, method: the lane log's
`run-refused` lines. Falsifier: a refused task whose cause cleared not briefed again within a minute, or the session woken more than
once a task and list for its refusals.
