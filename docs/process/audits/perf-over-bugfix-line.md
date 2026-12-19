---
kind: adopted
title: a performance task ranks above a process bugfix only when its estimated benefit clears 5 min/day
for: the scheduling policy keeps performance work first (the GM 2026-11-20) without a task of seconds a day outranking a bugfix that holds every landing; an estimate under the line ranks just after the bugfix class (461 T248)
measured: unmeasured
first-audit: over two weeks of handouts, each [perf] task of an estimate under 5 min/day that waited behind a bugfix, against what that bugfix's wait would have cost had the perf task gone first (make task-time's blocking minutes)
measurement: none yet; set as a GUESS knob by 461 T248 (2026-11-30) - the open estimates that day were 0.5 and 0.2 min/day, and a stalled landing cost 30-60 min each (464 T82, T59)
command: make rust-test CRATE=rust/guard/shared/queue ONLY="builder_queue::policy::tests::bugfix_rank"
falsifier: a [perf] task under the line whose wait behind bugfixes cost more minutes than the bugfixes it waited on saved, or a bugfix of no measurable effect handed out ahead of a perf task estimated at 1-5 min/day
threshold: one such case in a fortnight's handouts (GUESS)
cost: none at run time - one comparison per ranked [perf] task
last-audited: never
cadence-days: 30
covers: PERF_OVER_BUGFIX_MIN
---
`PERF_OVER_BUGFIX_MIN` (5.0 min/day, a GUESS) in `rust/guard/shared/queue/src/builder_queue/policy/benefit.rs`: a `[perf]` task whose
`[benefit: ...]` estimate is under it ranks after the bugfix class and before work of no class; at or over it, or unestimated, it keeps
its place in the perf class. Filed on 2026-11-30 ~12:25Z, when the policy ranked 462 T614 (0.5 min/day) above 464 T143, a `[bugfix]`
that refused every landing, and the brief for 464 T143 was refused as a departure until escaped with SCHED_OK. An unestimated task stays
in its class: the line reads an estimate, never its absence, and the GM's standing rule (performance first, 2026-11-20) holds where no
figure says the work is small. Weighed: ranking every bugfix above every perf task (drops the GM's performance-first rule outright);
reading a bugfix's own benefit (bugfix lines carry no estimate).
