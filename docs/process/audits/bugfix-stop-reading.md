---
kind: adopted
title: a bugfix whose line names a stopped lane, runner or landing ranks as blocking
for: a defect that stops the lane ranks above every class even when filed without BLOCKING=1 (461 T248); the tag alone still drives the blocking direct route
measured: 2026-11-30
measurement: the reading run over the 135 [bugfix] lines of every spec's tasks.md and tasks-done archive - it finds the lane and runner stops of 461 T59, T123, T127, T146, T58 ("a dead lane runner") and T248's "blocks every landing"; of the eight open untagged bugfix lines that day it reads only T248 as blocking
command: make rust-test CRATE=rust/guard/shared/queue ONLY="builder_queue::policy::tests::bugfix_rank"
falsifier: a [bugfix] read as blocking whose fix stopped nothing (a false fire), or a filed lane or runner stop the reading misses
threshold: one false fire, or two misses, in a fortnight's bugfix filings (GUESS)
cost: none at run time - one word scan per open [bugfix] line ranked
last-audited: 2026-11-30
cadence-days: 30
covers: NEAR_WORDS
---
`rust/guard/shared/queue/src/builder_queue/policy/stopped.rs`: a word of `STOPS` (stop, stalled, dead, blocks, ...) within `NEAR_WORDS` (3, a
GUESS) words of a lane, a runner, a landing or a batch's name `lane-<n>`, words split so a command's name (`lane-stop`) is one word. Read
only on a `[bugfix]` line, and only by the ranking (`policy::ranks_blocking`): the `[blocking]` tag's other readers - the direct route,
the escalation filing and the set-down hook - read the tag alone, since a fast-forward of main on a word match is a larger act than a
rank. Weighed: the tag only (464 T143 waited behind a 0.5 min/day perf task, 2026-11-30); any bugfix naming a lane (reads most lane
bugfixes, few of which stop anything).
