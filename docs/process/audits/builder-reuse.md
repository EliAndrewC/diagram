---
kind: adopted
title: a builder kept warm across tasks or a fresh one a task
for: the knob builder-reuse says whether a builder ends at its report and the next task gets a fresh agent (fresh, the default and the rule before the knob) or the session sends the next task's brief, the block make builder-brief printed, to a builder that has reported, by SendMessage, its cached context kept (warm) - read by l7r_shared::tiers::builder_reuse_at for the brief's line of the pool's log (rust/gate/crates/task/src/builder_brief.rs, its `reuse` field) and the note the brief prints the session under warm, and counted by make task-time's builder-reuse table (rust/gate/crates/measure/src/measure/task_time/reuse.rs); a record that does not read is fresh (462 T588)
measured: unmeasured
first-audit: make task-time over the first like window (461 FR-010) holding warm briefs, its builder-reuse section read against the fresh column of a like window before it
measurement: none yet under warm - every brief before 462 T588 was fresh, so the table's fresh column is the baseline: 2026-11-27T23:41Z to 2026-11-29T23:41Z (make task-time SINCE=48h, read 2026-11-29), 152 tasks landed in 107 briefs, 2.23 pool trees held time-weighted, brief to hand-in a median 16.7 min (2,112 min in all, 5 briefs open), 13.70M builder tokens a brief (mean), 13.36M of them cache reads, 98% of input; the comparison is make task-time over a like window (461 FR-010: eight hours or more of builder work, its concurrency stated - the trees held time-weighted and the machine's load) under each value
command: make tiers; make task-time SINCE=<ISO UTC> UNTIL=<ISO UTC> (its builder-reuse section); make rust-test CRATE=rust/guard/shared ONLY="tiers::tests"
falsifier: over like windows, warm's builder minutes from brief to hand-in a task (median) are no lower than fresh's, or its tokens a task (mean) are higher with no fall in minutes - then warm carries nothing and the knob goes back to fresh; or a warm builder reaches the 300k context cap or hands off more often than fresh's 16-22% at one to three jobs (scripts/container/builder-brief.md's Why)
threshold: warm kept only where its median builder minutes a task are at least 10% under fresh's and its mean tokens a task no more than 10% over (GUESS knobs, set before any warm figure exists)
cost: under warm, a builder's context grows across its tasks, so its later tasks read more cache a call and come nearer the context cap; under fresh, each task's builder re-reads the brief rules and the code it needs (10 to 20 minutes a handoff, the brief rules' measured figure, for a builder that ran out of room)
last-audited: never
cadence-days: 14
covers: builder-reuse
covers: BUILDER_REUSE
covers: rule of scripts/container/builder-brief.md: a builder ends at its report and is not kept for follow-up, the knob builder-reuse the one exception
---

The ruling behind it, the GM's words (`specs/461-landing-lane/request.md`, 2026-11-28, late evening): "the fact that warm builders
can make use of cached context maybe does imply that it would be better to use them sometimes, but again, that's the kind of
thing that a process reviewer should be able to affect with a tunable knob and review".

The value moves only by its record (`make tiers SET=builder-reuse=<fresh|warm> REASON="<why>"`), which writes a knob line on the
lane's log; each brief's line of the pool's log carries the value it was briefed under, so a window holding both is split task by
task, not at the knob line.

474 T24 read scripts/container/builder-brief.md whole on 2026-12-02: its rules this entry holds are the `rule of scripts/container/builder-brief.md` covers lines.
