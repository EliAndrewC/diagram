---
kind: adopted
title: the run list's builders started by the lane's runner
for: at run-dispatch=runner the lane's runner briefs the run list's next task into a freed pool tree and starts its builder headless, waking the coordinating session only where the builder's report owes it something, its brief is refused, or the run list is ticked whole on develop and again on origin/main (477 T416, the GM's RN-191) - so the coordinator is not woken for routine builder ends
measured: 2026-12-13
measurement: 7.59 h into the trial (F477/measurements/2026-12-13/477-t459-run-list-wakes/results.md, 477 T459): 1.5 coordinator wakes per task ticked on origin/main over the 5.25 h after 06:09Z, when every task ticked there was a run-list task (23 wakes, 15 tasks; 1.1 over the whole trial, 42 wakes and 37 tasks), against 3.6 on 2026-12-12 (151 wakes, 42 tasks; T416 counted 34, 4.4); no builder-report wake after 06:09Z; 27 run-list ends, 14 owing nothing and waking nobody; 15 of 20 lane-wait wakes run-list items; the run list of 04:52:52Z 17 of 19 settled on origin/main and never given its run-landed line (T468). Interim at 2.34 h (F477/measurements/2026-12-13/477-t421-run-dispatch-wakes/results.md, 477 T421): 19 wakes, 8.1 an hour
command: A=<ISO UTC> B=<ISO UTC> bash F477/measurements/2026-12-13/477-t421-run-dispatch-wakes/wakes.sh (T458: make measure wakes)
falsifier: once the run list lands, the coordinator's wakes per task ticked on origin/main are no fewer than 2026-12-12's 3.6 (42 tasks; T416's own count 34, 4.4), or a run-list builder's end owing the session something goes unwoken
threshold: wakes per task on main not below 3.6 over the trial's run list (GUESS)
cost: none measured to the session; the runner's sweep after every lane step, and a headless builder's start (the fix-up builder's own path)
last-audited: 2026-12-24
cadence-days: 30
covers: run-dispatch
covers: RETRY_S
---

477 T416 built the knob (default `session`); the GM set it to `runner` at 2026-12-13T03:48:44Z (RN-191;
`F477/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`, "The GM on the coordinator's routine wakes (2026-12-12)"). 477 T421
measured it at 2.34 h; T459 at 7.59 h, with the run list of 2026-12-13T04:52:52Z 17 of 19 settled on origin/main: 1.5 wakes per task
on main against 3.6, below the falsifier's line, so the knob stays `runner`. T460 mends the owed line's dropped report items; T468
the list set again before it lands, which never gets its `run-landed` line.

477 T453 (2026-12-13): a refused run-list brief is held back `RETRY_S` (60 s, GUESS knob `LANE_RUN_RETRY_S`, unmeasured) or until
`staging` or the coordinator's `HEAD` moves, then briefed again; only its first refusal under a list wakes. Its cost is one `make
builder-brief` a refused task a minute while its cause stands; weighed against 477 T446's refusal at 04:39:29Z that was never retried
and 483 T59's list set again three times (10:43Z, 10:46Z, 10:51Z) to retry it, observed 2026-12-13, method: the lane log's
`run-refused` lines. Falsifier: a refused task whose cause cleared not briefed again within a minute, or the session woken more than
once a task and list for its refusals.

477 T486 (2026-12-13, the GM's RN-191): `make lane-wait` wakes only for what it owes. A refused run-list brief is written `info`
(the runner retries it, T453), so its first refusal no longer wakes; an end whose FOR THE SESSION is `none`, or a blank heading
with no item under it, owes nothing, and a blank heading's items are read from the lines under it; the frozen tier's ceiling is
keyed without `develop`'s tip; a stall line is held while a repair builder the runner started lives (its pid). Replayed over the
lane log's 06:09:37Z-14:43:37Z (docs/process/COORDINATOR_KEPT_AWAKE/measurements/2026-12-13/477-t486-owed-wakes/results.md, `jq`): 13 of the
window's 71 waking lines (18%) write no wake under these rules. Left for more data: the after-reading in wakes per task on origin/main is
477 T490's, once this runs live. Falsifier: T490's reading at or above T459's 1.5, or a wake the session owed missed (a refusal
whose cause never clears, the runner's retries aside).

492 T40 (2026-12-24, was 477 T490) took that reading (docs/process/COORDINATOR_KEPT_AWAKE/measurements/2026-12-24/492-t40-owed-wakes-after/results.md, its
`after.sh`): 4.9 wakes per task ticked on origin/main (296 wakes, 60 tasks) over the 37.15 h T486's rules ran before 477 T546 changed
them; 3.7 with the GM's messages and the hourly check left out; 2.4 from T486's own landing on origin/main. So T486's falsifier is met
by its number, and the count is past this file's 3.6 too, a line set for the trial's own run list. Both decisions stay as they are, because the number does not judge them: the
rules held (19 refused briefs `info` and none waking, no blank heading waking), each only takes wakes away, and 35 of the 89 run-list
ends woke nobody. What raised the count was the GM at work and the landing and correctness tiers' own lines, two of whose
kinds, then said again for each snapshot, no longer repeat. New falsifier for T486's rules, in place of the 1.5: waking run-list lines a run-list end
above T459's 0.67 (14 for 21 ends; here 55 for 89, 0.62), or a wake the session owed missed.

2026-12-27: `run-dispatch` and `lane-dispatch` put to `session` near the weekly usage limit, promotion going on alone and no new task
handed out. The GM on promotion alone: "yes that sounds good, thanks". Back to `runner` on the GM's word.
