---
kind: adopted
title: the map and building review agents
for: a new or changed map or sheet is judged by eye for what a measurement cannot: circulation, a place's distinctness, a glyph's reading, a size against an independent anchor, and a fix of the GM's complaint
measured: 2026-12-01
measurement: use: dev/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - building-review 145, settlement-review 135 (plus its second-pass rows), glyph-check 243, size-audit 36, fix-check 5; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: map and building reviews: agents 0.0 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: .claude/agents/building-review.md
covers: .claude/agents/settlement-review.md
covers: .claude/agents/glyph-check.md
covers: .claude/agents/fix-check.md
covers: .claude/agents/size-audit.md
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Run only on their occasions (docs/reviews.md).
