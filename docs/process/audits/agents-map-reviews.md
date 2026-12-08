---
kind: adopted
title: the map and building review agents
for: a new or changed map or sheet is judged by eye for what a measurement cannot: circulation, a place's distinctness, a glyph's reading, a size against an independent anchor, and a fix of the GM's complaint
measured: 2026-12-01
measurement: use: docs/records/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - building-review 145, settlement-review 135 (plus its second-pass rows), glyph-check 243, size-audit 36, fix-check 5; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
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
covers: standing orders of .claude/agents/building-review.md: the paired gate green first and re-run before the verdict; the sheet's PNG read first, then its SVG, notes and the program docs; make pack-audit run, each vacancy judged; an interior sweep of every subdivided building; only the sections the occasion owes; the fixed reply block; the verdict recorded by make review-verdict
covers: standing orders of .claude/agents/settlement-review.md: the paired gate green first; the map compared with every other pool map of its tier, three structural facts named (the twin detector); the PNG, manifest, spec and notes read; the declared economy checked, a new tier's fabric judged; the fixed reply block; the verdict recorded by make review-verdict; pinned to sonnet
covers: standing orders of .claude/agents/glyph-check.md: the paired gate green first and re-run before the verdict; each earlier finding disposed of by a record that read the thing itself; every instance found, the PNG, SVG, manifest and notes read; an inside claim counted by pixel color; the fixed reply block; the verdict recorded by make review-verdict
covers: standing orders of .claude/agents/fix-check.md: the paired gate green first and re-run; the GM's complaint answered at fit zoom on the first line; an inside complaint counted in pixels; before (main) and after (the clone) compared at the place; each offered record checked to have read the thing itself; the verdict recorded by make review-verdict; pinned to sonnet
covers: standing orders of .claude/agents/size-audit.md: the paired gate green first and re-run; an independent historical anchor researched on the web for each instance, quoted; the size table and the program docs read for the audited kind; the drawn-to-real ratio and a band to record; the verdict recorded by make review-verdict
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Run only on their occasions (docs/guidance/process/reviews.md).

474 T24 read each file above whole on 2026-12-02 (T04 had written this entry from the descriptions and the ledger's rows): the `standing orders` covers lines are each file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.
