---
kind: adopted
title: the process-judging agents
for: a spec does what the GM asked, a finding reaches him only once filtered, a stuck process gets one binding ruling, a guard message keeps what its reader needs, and a work budget is derived soundly
measured: 2026-12-01
measurement: use: docs/records/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - spec-fidelity 2,621, spec-fidelity-verify 287, escalation-check 259, work-budget 238, message-check 122; round-arbiter keeps its own log; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: plan review agents 1,696.2 min (19.2% of the tasks' side) and arbiter agents 3.4 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: .claude/agents/spec-fidelity.md
covers: docs/process/reviews/spec-fidelity-mode-2.md
covers: .claude/agents/spec-fidelity-verify.md
covers: .claude/agents/escalation-check.md
covers: docs/process/reviews/escalation-check-promise.md
covers: .claude/agents/round-arbiter.md
covers: docs/process/reviews/round-arbiter-hour.md
covers: .claude/agents/message-check.md
covers: .claude/agents/work-budget.md
covers: standing orders of .claude/agents/spec-fidelity.md: every figure with a unit checked for an m:<key> or a one-shot label before anything else, else NOT-REVIEWABLE; each keyed figure's command re-run (make figures); MODE 2 the request walked clause by clause, eight questions in order; MODE 4 the plan's sha256 recorded, the whole plan read, every decision classed and recorded (make plan-verdict); a long job waited on in its own turn (timeout 170 tail); reads batched in one message
covers: standing orders of .claude/agents/spec-fidelity-verify.md: every keyed figure re-run (make figures); three steps in order - each earlier item confirmed, the changed passages read in full, the ids grepped; a long job waited on in its own turn; a fifth failing round sent to the round arbiter; reads batched in one message
covers: standing orders of .claude/agents/escalation-check.md: every norm the draft cites verified in the clone; five tests an item; the draft's measurements checked to be of the current state; MODE PROMISE finds the existing guard before ruling and records it (make promise-ruled, make task-add or make owe); the fixed reply form; reads batched in one message
covers: standing orders of .claude/agents/round-arbiter.md: the bundle alone read, all reads in one message; one ruling a trigger; every bundle asked whether it is packing a number; a tooling fix priced in fix_minutes past question 3's bar; an hour trigger's four step-back questions; the ruling recorded by make arbiter-ruled
covers: standing orders of .claude/agents/message-check.md: the bundle read once; FIDELITY and BREVITY judged for each message; a fixed block a message, recorded by make guard-messages KEY= VERDICT= BY=; pinned to sonnet
covers: standing orders of .claude/agents/work-budget.md: the rubric read first every time; MODE BUDGET its own estimate at 40 households written before the derivation's count is read, five questions in order; MODE AUDIT four questions; a raise past twice its first budget judged as one of two independent dispatches
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. spec-fidelity is `SPEC_REVIEWED_BEFORE_BUILD`'s; escalation-check the GM's 2026-09-12 ruling; round-arbiter replaces his waiver at a tripwire (feature 432). The caps that send work to the arbiter are review-rounds-and-holds.md's.

474 T24 read each file above whole on 2026-12-02 (T04 had written this entry from the descriptions and the ledger's rows): the `standing orders` covers lines are each file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.
