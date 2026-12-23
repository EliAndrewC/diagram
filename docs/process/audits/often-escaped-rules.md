---
kind: adopted
title: the most-escaped rules outside the guard modules - the plan gate, the pool's idle check, the scheduling policy, the claims gate and make's fresh build
for: a rule that is escaped more often than obeyed is either refusing correct work or being dodged, so each of these escapes is counted on a cadence and the rule reshaped, its escape made the default, or the habit stopped
measured: 2026-12-02
measurement: make audit's guard firings (~/.claude/guard-log/, 2026-08-30 to 2026-12-02 about 10:58Z, the test fixtures' rows left out) - plan-gate blocked 915, escaped 1,646 (64%), PLAN_REVIEW_OK 1,519 of them, and its bypass records' held lists: 1,285 PLAN_REVIEW_OK records, 1,281 before 451 T262 wrote what was held, 4 at a push with blocks held; pool-idle blocked 207, escaped 1,899, passed 229 (90%), POOL_IDLE_OK 900 and LANE_WAIT_OK 884; perf-first (task-start's scheduling-policy check) blocked 45, escaped 361 (89%), PERF_LATER_OK 359 and SCHED_OK 2; claims-gate blocked 1,347, escaped 523 (28%), all CLAIMS_OK; make blocked 30, escaped 1,461 (98%), FRESH 775, SCHED_OK 592 (make builder-brief's departure from the policy's pick), COVER_OK 38, a FRESH with no reason 30. Use only: whether each escape was right is not yet read
command: make audit (the Guard firings rows of plan-gate, pool-idle, perf-first, claims-gate and make, by rule; the PLAN_REVIEW_OK held table); make guard-log GUARD=<each> for the reasons
falsifier: an escape rate that stays past one half over the cadence, read with a sample of 20 reasons: most reasons naming a cause the rule could see for itself (the rule should take it) or a standing reason repeated from turn to turn (the escape has become the default)
threshold: past 50% escaped over thirty days for a rule, or more than 10 of 20 sampled reasons a standing or tool-visible cause (GUESS)
cost: each escape's reason written and its record kept; each refusal read and answered, about a turn's wait each
last-audited: 2026-12-02
cadence-days: 30
covers: escape PLAN_REVIEW_OK
covers: escape POOL_IDLE_OK
covers: escape LANE_WAIT_OK
covers: escape PERF_LATER_OK
covers: escape SCHED_OK
covers: escape CLAIMS_OK
covers: escape FRESH
covers: escape COVER_OK
---

474 T24, written 2026-12-02 from 474 T04's listing of the often-escaped rules beyond the guard modules (agenda item 13's third
source). The mechanisms are each covered by their own entry: the plan gate's escape by `plan-gate-escape.md` (its rule:
`tick_gate` and `bypass_record` in `rust/gate/crates/plan/src/plan.rs`, `scripts/gates/plan-gate.sh`); the pool's idle check and
its two escapes by `pool-idle-queue.md` (`rust/guard/builders/src/guards/pool_idle_hooks.rs`); the scheduling policy's pick by
`perf-over-bugfix-line.md` (`rust/gate/crates/task_tick/src/task_start.rs`, where `PERF_LATER_OK` is `SCHED_OK`'s older name, 461 T104);
the claims gate by `landing-phases-and-steps.md` (`scripts/gates/claims-gate.sh`; the claims switch is at `report`). make's `FRESH=1`
(`FRESH_ESCAPE` in the Makefile: `make static`, `make rust-test` or `make counters-inert` with the build's reuse off) had no entry,
so this one is its; `COVER_OK` is read by no code today (the Makefile's export list alone names it), its 38 rows history, so its
first audit drops it from that list or finds its reader. This entry audits the escapes themselves: the 2026-12-02 counts are the baseline the next audit reads against.

Not yet read: whether the escapes were right. make's FRESH is a rebuild the session asks for on purpose, so its rate may measure
how often a rebuild is wanted rather than a dodge; the first audit's sample of reasons says which. Of the plan gate's 1,285
PLAN_REVIEW_OK records, 1,281 predate 451 T262's held list, so what they held is not known; the next audit counts the records
since.
