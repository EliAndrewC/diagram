---
kind: adopted
title: the builder count steps itself down while another container is busy or the build slots' waits run high, and back up once neither is
for: the builders at once give way when another container on the host contends for disk and CPU, or when the host's build slots keep its builders waiting (461 T244), and take their trees back when it is done, without the session stepping the count by hand
measured: 2026-11-30
measurement: on 2026-11-30 the session stepped from four builders to three by hand when the GM's other container ran; the host reading of about 06:35Z put that container at io full avg60 16.51 and the two idler ones at 1.64 and 4.07 (the 3% line falls between the idle and the compiling); 461 T159's search settled four builders and its stop at host io full avg300 5%; every threshold below is the GM's task line's, unmeasured as a rule; 461 T242 measured the pool trees' build-slot waits at 429 min in the 14.8 h after the three tiers' switch (about 9.7 min a tree-hour at about 3 trees) against 14.3 in the night's 10 h (about 0.4), which SLOT_LINE (3) falls between
command: make sampler (the stepped count, its ceiling, since when and why); grep builders-auto "$(git rev-parse --path-format=absolute --git-common-dir)/l7r-lane/lane.jsonl" (each step with its figures, `slot_wait` among them); grep -o '"slot_wait":{[^}]*}' the samples file (each sample's reading); make sampler-report (its steps in the window); make rust-test CRATE=rust/gate/crates/measure (measure::sampler::adjust::tests); make rust-test CRATE=rust/guard/shared (builder_auto, builder_queue's count)
falsifier: a step down with no other container busy by make sampler-report's lines and the host under 5% (a false reading), the count stepping more than twice an hour (the rule hunting), hand-ins a clock hour at the stepped-down count no better than at the ceiling while the other container ran (the step costs and buys nothing), the count held under the ceiling for an hour after every other container went quiet, or a step down on slot waits with make sampler-report's slot-wait minutes a tree-hour no lower an hour after it (the step buys no less waiting)
threshold: any of the falsifier's reopens the knobs: OTHER_IO_FULL60_PCT (3), OTHER_CPU_CORES (2), HOST_DOWN_PCT (5) and HOST_DOWN_S (600), HOST_UP_PCT (3) and HOST_UP_S (1200), QUIET_S (600), STEP_GAP_S (600), FLOOR (2), SLOT_LINE (3 min a tree-hour), SLOT_RATE_S (600), SLOT_DOWN_S (600), SLOT_UP_S (600) - each a GUESS
cost: one read of the stepped count's file and the sampler's pid and /proc stat each time a reader asks the builder count (the pool-idle Stop guard, make builder-next, a handout); a step writes one small file and one line of the lane's log; a builder fewer for at least ten minutes a step; each sample reads only the event logs' lines written since the last (their ends taken at the sampler's start), a few KB
last-audited: 2026-11-30
cadence-days: 7
covers: rust/gate/crates/measure/src/measure/sampler/adjust.rs
covers: rust/gate/crates/measure/src/measure/sampler/adjust/slots.rs
covers: rust/guard/shared/src/builder_auto.rs
covers: OTHER_IO_FULL60_PCT
covers: OTHER_CPU_CORES
covers: HOST_DOWN_PCT
covers: HOST_DOWN_S
covers: HOST_UP_PCT
covers: HOST_UP_S
covers: QUIET_S
covers: STEP_GAP_S
covers: FLOOR
covers: SLOT_LINE
covers: SLOT_RATE_S
covers: SLOT_DOWN_S
covers: SLOT_UP_S
---

461 T231 (the GM 2026-11-30, as T230). After each sample the clone's sampler asks the rule over its last twenty minutes of
samples: DOWN one while any other container's io full avg60 is over 3% or its CPU over 2 cores, or while the host's io full
avg300 has stayed over 5% for ten minutes; UP one once no other container has been busy for ten minutes and the host's io full
avg300 has stayed under 3% for twenty; never past the tiers' builders setting (`make builders-set`, the ceiling) nor under two;
no two steps within ten minutes. A step writes `<git common dir>/l7r-builders-auto.json` and a `knob` line of the lane's log
(`builders-auto`, from, to, why, who, the figures), as `make builders-set` writes its knob line, and a line of `sampler.log`.

**The build slots' waits (461 T244).** Under the three tiers the host sits at its build-slot ceiling (461 T242), and a builder
past it adds waiting, not throughput. Each sample carries `slot_wait`: the pool trees' `slot-wait` minutes (not a scratch
hold, not the lane's nor the correctness tier's tree - `make sampler-report`'s column's waits) in the last ten minutes, over the
tree-hours its samples held. DOWN one when it has stayed over 3 min a tree-hour for ten minutes; an UP also needs it under the
line for ten. No tree held is no reading, never over. A wait's line is written at its end, so a long wait counts once it ends.

**What reads it.** `l7r_shared::builder_queue::builders` - the count `make builder-next`, the pool-idle Stop guard and a
handout keep filled - takes the recorded count lowered to the stepped one, `L7R_BUILDERS` still over both. NOT the pool's cap nor
the trees the cache sweep keeps warm (`builder_pool::cap`, `builder_queue::recorded`): a step is a builder fewer for a while, and
a tree's warm cache (7 to 13 GB, its first cold checks 166 to 198 s) is not thrown away for it.

**A count only while its sampler lives.** The stepped count is read only while the clone's sampler pid file names a living
process with its start time; the sampler removes it at its end. A sampler started or rebuilt has no history, so it waits a
window out before a step up or a host step (a busy other container still steps it down at once).

**An unknown reading of the others** (host-diag absent or failing, `dev/audits/host-contention.md`) is no other container seen:
the host's pressure, which holds theirs, still steps the count down, and nothing holds the count low on a reading it cannot make.

Weighed and not taken: setting the tiers' `builders` knob itself (a commit in the clone a step, and the ceiling lost); lowering
the pool's cap (the sweep would evict warm trees); holding the count low on an unknown reading (a broken door would hold the pool
at two for good).
