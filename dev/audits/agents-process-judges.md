---
kind: adopted
title: the process-judging agents
for: a spec does what the GM asked, a finding reaches him only once filtered, a stuck process gets one binding ruling, a guard message keeps what its reader needs, and a work budget is derived soundly
measured: 2026-12-01
measurement: use: dev/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - spec-fidelity 2,621, spec-fidelity-verify 287, escalation-check 259, work-budget 238, message-check 122; round-arbiter keeps its own log; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: plan review agents 1,696.2 min (19.2% of the tasks' side) and arbiter agents 3.4 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: .claude/agents/spec-fidelity.md
covers: .claude/agents/spec-fidelity-verify.md
covers: .claude/agents/escalation-check.md
covers: .claude/agents/round-arbiter.md
covers: .claude/agents/message-check.md
covers: .claude/agents/work-budget.md
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. spec-fidelity is constitution XVI's; escalation-check the GM's 2026-09-12 ruling; round-arbiter replaces his waiver at a tripwire (feature 432). The caps that send work to the arbiter are review-rounds-and-holds.md's.
