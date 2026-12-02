---
kind: adopted
title: the pop-up and research-claims check agents
for: a map's pop-up says only what the research supports and the engine's claims match the code, with triage sending on only what a change bears on
measured: 2026-12-01
measurement: use: dev/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - impl-drift 1,337, modal-depiction 473, modal-research 238, modal-form 223, claims-triage and modal-triage none apart; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: claims round agents 0.6 min in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: .claude/agents/modal-depiction.md
covers: .claude/agents/modal-form.md
covers: .claude/agents/modal-research.md
covers: .claude/agents/modal-triage.md
covers: .claude/agents/claims-triage.md
covers: .claude/agents/impl-drift.md
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. The claims switch is at `report` (feature 445): a finding is listed, not refused. The triage agents came of the cost of sending every claim on (feature 430 T06, D6; TRIAGE_SKIP_MAX).
