---
kind: adopted
title: the standing workflow steps the CLAUDE.md files and docs/ make mandatory
for: every step a session, builder or agent must always take in the development workflow - a review before implementing, a verdict before checking, a gate before landing, a ledger row for every pass - earns its minutes and tokens by what it catches
measured: unmeasured
first-audit: over thirty days, each step's minutes and tokens (make task-time's category and make-target rows; make review-cost for the review steps) against what it caught that the next step would not have (make review-yield's author-missed column for reviews; red gates and refusals answered for the gates)
measurement: read 2026-12-02 by 474 T24: the grep and reading of doc-rules-waits.md (1,202 hits over the CLAUDE.md files and docs/, 142 standing process rules kept); this entry holds the STEP rules of the workflow, review and landing, each a covers: line; the targets, gates and guards each names are covered by their own entries (gate-chain-targets.md, landing-phases-and-steps.md, push-process-checks.md, the guards-*.md entries), so what is audited here is whether the step is still owed at all
command: the grep of doc-rules-waits.md over the same files; make task-time SINCE=24h; make review-yield; make guard-log GUARD=plan-gate, check-bundle, escalation, builder-stop, set-down
falsifier: a step that, skipped in a measured trial or a replay, loses no finding and lets no defect through, or whose minutes exceed what it catches
threshold: a step costing more than 30 min a day across tasks with no catch the later steps missed in thirty days (GUESS)
cost: the step's own minutes and tokens, as make task-time and make review-cost book them
last-audited: never
cadence-days: 30
covers: rule: a spec is reviewed by spec-fidelity against the GM's words before implementation, a plan's changed blocks before ticks and landings (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md, docs/guidance/process/guards/CLAUDE.md, docs/process/process-decisions.md)
covers: rule: make decide before a plan review or a task's checks run (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md, docs/process/process-decisions.md)
covers: rule: answer the approach checklist per task before the tick, and again after a trigger (docs/guidance/process/approach-checklist.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a task's closing step - closing-checks backgrounded, the plan section and decide written meanwhile, make quick again if the section moved (CLAUDE.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a trial is measured first and reviewed once when Done (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: the regression baseline is taken in a detached worktree, never a stash, each failure checked against the session's own tree (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: sync in at the start of every piece of work - sync-with-main.sh sync-in in the session's tree (CLAUDE.md, docs/guidance/process/worktrees.md)
covers: rule: stop-work - commit in the tree, then make file-staged under the staged tiers or sync-with-main.sh done at hand-in-base origin, engine code gated on a green make done (CLAUDE.md, docs/guidance/process/worktrees.md)
covers: rule: a task lands by make land; the batch gate runs when the pipeline drains and always before the session stops (CLAUDE.md, l7r/diagram/CLAUDE.md, docs/process/process-decisions.md)
covers: rule: a builder's tree runs the first tier of checks only, the full gate once over the batch (docs/process/process-decisions.md, scripts/container/builder/common.md)
covers: rule: a builder is dispatched only with the block make builder-brief prints, sized one task (docs/guidance/process/guards/CLAUDE.md, docs/process/process-decisions.md, scripts/container/builder-brief.md)
covers: rule: a free pool tree is fed while a READY queue entry stands (docs/guidance/process/guards/CLAUDE.md, docs/process/process-decisions.md, scripts/container/builder-brief.md)
covers: rule: a builder may not end while its task's plan section lacks a current CLEAR (docs/guidance/process/guards/CLAUDE.md)
covers: rule: a review check runs only on its occasion, launched early in the background once the gate is green (docs/guidance/process/reviews.md, docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: every review pass and finding is a ledger row, written in the same commit (CLAUDE.md, docs/guidance/process/reviews.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: escalation-check filters every finding or question for the GM before it is sent (CLAUDE.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a check is improved by its general rule first, proved to fire on the unfixed artifact, then the artifact fixed (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md, docs/guidance/maps/buildings.md)
covers: rule: an ad-hoc agent states its model - sonnet to read, a SESSION_MODEL line to judge or build (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: a tripwire is read before it is obeyed - the owing diff and the round counts checked (docs/guidance/process/approach-checklist.md)
covers: rule: an arbiter's tooling fix is built and closed by make arbiter-fix-done before the tick (docs/guidance/process/spec-kit-and-reviews.md)
covers: rule: a feature closes only with make feature-report and its carried keys (CLAUDE.md, docs/guidance/process/guards/CLAUDE.md)
covers: rule: a deferred one-off promise is written with make owe (docs/guidance/process/guards/CLAUDE.md)
covers: rule: a turn does not end while a refused agent dispatch is unsent or unrecorded (docs/guidance/process/guards/CLAUDE.md)
covers: rule: a started feature's tasks left open at a stop take make set-down (docs/guidance/process/guards/CLAUDE.md)
covers: rule: a feature in progress lands only finished work through its active task (docs/guidance/process/guards/CLAUDE.md)
covers: rule: a feature is filed only with the GM's approval, quoted in its Approved line, proposed in the turn's final message (CLAUDE.md, docs/guidance/process/guards/CLAUDE.md, docs/guidance/process/approach-checklist.md)
covers: rule: a guard-file edit carries a reason or follows make guard-edit; a changed guard message gets a message-check PASS before landing (docs/guidance/process/guards/CLAUDE.md, scripts/container/builder/common.md)
covers: rule: every task-time and logged time is read from the event log or date -u, never from memory (docs/guidance/process/approach-checklist.md, docs/guidance/process/iteration-loop.md)
covers: rule: fix defects where found, with the same verification (CLAUDE.md, docs/guidance/process/spec-kit-and-reviews.md, docs/guidance/process/reviews.md)
covers: rule: a large file is edited through its make target, and the lookups known to be needed are batched in one turn (CLAUDE.md, docs/guidance/process/iteration-loop.md, docs/guidance/process/efficiency-tooling.md)
covers: rule: a docs-only diff skips the gate, and no suite the gate just ran is re-run (docs/guidance/process/iteration-loop.md)
covers: rule: a paid CodeBuild run needs its five conditions, a green local check first (docs/guidance/process/guards/CLAUDE.md)
covers: rule: a work budget's first setting needs a SOUND, a raise a SOUND re-derivation, and a changed stage is held to it at the push (CLAUDE.md, docs/guidance/process/work-budget-rubric.md, docs/guidance/process/guards/CLAUDE.md)
---

474 T24, written 2026-12-02; the reading's method is `doc-rules-waits.md`'s. The research steps are
`doc-rules-research-steps.md`, the engine and map ones `doc-rules-engine-and-map-steps.md`.
