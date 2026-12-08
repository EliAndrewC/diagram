---
kind: adopted
title: the serializations the CLAUDE.md files and docs/ order
for: work that would corrupt or falsify each other runs one at a time - a test beside a gate, two writers on the pool, two landings on main, two claims of a number - and nothing is serialized that could safely run side by side
measured: unmeasured
first-audit: over thirty days, for each rule below, the minutes one side waited on the other (make task-time's waiting rows and the lane's log) against the incidents it is there to stop (a false red, a lost push, a doubled number), and for the builder and slot counts the readings their own entries already take
measurement: read 2026-12-02 by 474 T24: the grep and reading of doc-rules-waits.md (1,202 hits over the CLAUDE.md files and docs/, 142 standing process rules kept); this entry holds the SERIAL ones, each a covers: line; the counts the builder and slot rules set are measured in parallel-builder-count.md and build-slot.md, the locks in their own entries
command: the grep of doc-rules-waits.md over the same files; make task-time SINCE=24h; make guard-log GUARD=gate-write, engine-freeze, agent-prefix, batching for the enforced ones
falsifier: a serialization whose two sides, run together in a measured trial, give the same results with no incident, or whose waits exceed what the incident it stops would cost
threshold: a serialization holding more than 30 min a day of waiting with no incident it stopped named in thirty days (GUESS)
cost: the waiting minutes on the serialized side, as make task-time books them
last-audited: never
cadence-days: 30
covers: rule: never run a test beside a running gate; two writers on the pool give a false red (l7r/diagram/CLAUDE.md, docs/guidance/process/reviews.md)
covers: rule: make quick and make done never share a command, and no review launches alongside make quick (docs/guidance/process/iteration-loop.md, docs/guidance/process/reviews.md)
covers: rule: nothing is written to the tree while a gate runs (docs/guidance/process/approach-checklist.md, rust/guard/CLAUDE.md)
covers: rule: landings go one at a time, through the lane's tree, the push to main under a lock (docs/guidance/process/worktrees.md, docs/guidance/process/guards/CLAUDE.md, docs/process/process-decisions.md)
covers: rule: a feature number comes only from make claim under one host-wide lock (docs/guidance/process/worktrees.md, CLAUDE.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: only render-sync runs in /diagram, no other generator, test or write (docs/guidance/process/worktrees.md, CLAUDE.md)
covers: rule: no engine edit in the tree a running map review reads; draft outside it until it returns (l7r/diagram/CLAUDE.md)
covers: rule: decide first, then check - no review check before the task's decisions carry a verdict (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a wave of four or more checks of one type goes as one check-wave Workflow (CLAUDE.md, docs/guidance/process/reviews.md, docs/guidance/process/spec-kit-and-reviews.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: one review artifact, one unit, per agent; two check rounds a unit before the arbiter (CLAUDE.md, docs/guidance/process/iteration-loop.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a builder's commit reaches the carry's tree by make carry, never a hand cherry-pick (docs/guidance/process/worktrees.md, scripts/container/builder-brief.md)
covers: rule: a task bundle files one plan section, its refusals all asked first, nothing written while one stands (docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: at most two code builders at once in reused pool trees, more only for batches that compile nothing (docs/process/process-decisions.md, scripts/container/builder-brief.md)
covers: rule: compiling cargo calls run through the machine-wide build slots (docs/process/process-decisions.md)
covers: rule: a research page is worked in two fresh sessions, write then check-and-apply (docs/guidance/research/research-doctrine.md, docs/guidance/research/research-record-rules.md, CLAUDE.md)
covers: rule: coordination files are read by line and written by append, never whole (docs/guidance/research/research-doctrine.md, CLAUDE.md)
---

474 T24, written 2026-12-02; the reading's method is `doc-rules-waits.md`'s. One line a rule, its files beside it.
