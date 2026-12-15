---
kind: adopted
title: the citation trials - each converted decision's rule sites listed and cited by the conversion procedure's citation step, one trial at a time, before the rollout to the other decisions
for: a rule's every enforcing and instructing site names its ident, so its refs.json lists its readers; the GM's gate (2026-12-13) holds the rollout until he reviews trials 1-5's minutes, tokens, missed sites, duplicates and procedure changes
measured: 2026-12-15
first-audit: after trial 5, the five figures files side by side - minutes and tokens per trial, sites missed (found later by a check or review), and whether each trial's procedure changes cut the next one's close-out
measurement: docs/records/measurements/2026-12-15/citation-trials/GATE_PREFLIGHT_FIRST.md - trial 1 (485 T24): 25.6 min builder, about 33 min and about 649k tokens close-out, 8 sites and 13 citation lines (refs.json 1 -> 18), 0 duplicates, 3 procedure changes made and 5 filed; docs/records/measurements/2026-12-15/citation-trials/NO_POLLING.md - trial 2 (485 T33): 16 min builder, about 30 min and about 500k tokens close-out, 26 sites (refs.json 3 -> 33), 1 duplicate, format runs 15-8-6; docs/records/measurements/2026-12-15/citation-trials/COORDINATOR_KEPT_AWAKE.md - trial 3 (485 T39): 18 min builder, about 40 min checks plus about 26 min re-conversion of a stale decision, 33 sites, drift 48/49, format runs 33-32-20; docs/records/measurements/2026-12-15/citation-trials/PLAN_REVIEWED_BEFORE_TICK.md - trial 5 (485 T57): about 35 min builder (1,302k tokens), about 40 min and about 538k tokens close-out in one close-out-cycle dispatch (3 main-session turns with two resumes), 31 sites plus 3 pointer sites (refs.json 9 -> 54), 0 duplicates, format accepted on its 4th run (ask:PLAN_REVIEWED_BEFORE_TICK-format), drift 50/54 then 45/54 IN-STEP (code drifts filed 485 T77-T80, T82); docs/records/measurements/2026-12-15/citation-trials/COMPILER_RUNS_SUPERVISED.md - FROM-SCRATCH conversion 1 of 5 (485 T67): builder at most 23 min for conversion and citing together (the split unmeasured), about 42 min and about 589k tokens close-out checks plus 313k in 3 fix rounds, 2 main-session turns, 16 rule-citation lines plus 1 bare (refs.json 17), 0 duplicates, format runs 15-7-9 then the arbiter's continue (ask:COMPILER_RUNS_SUPERVISED-format), quiz PASS, drift 16/17 IN-STEP (CEILING MISLABELED, filed T84), scope waived (ask:t67-procedure-close)
command: make process-refs IDENT=GATE_PREFLIGHT_FIRST
falsifier: a trial's close-out costs more than its citation step twice running after the procedure changes trial 1 filed (the close-out is the step to cut, not the citations), or a site the step missed is found after a trial closes
threshold: either, once (GUESS)
cost: one builder and one close-out per converted decision
last-audited: never
cadence-days: 14
---
485 T23 wrote the citation step into `docs/process/procedures/process-decision-conversion.md`; 485 T24 ran it on
GATE_PREFLIGHT_FIRST (trial 1). The GM's words: `specs/486-one-writer-one-home/request.md`, the 2026-12-13 entries. Trials
2-5 (NO_POLLING, COORDINATOR_KEPT_AWAKE, TASK_TICK_BRANCH, PLAN_REVIEWED_BEFORE_TICK) add their figures files here.
