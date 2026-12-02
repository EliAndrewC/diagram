---
kind: adopted
title: the research-pass agent and the dormant perf-audit
for: a research question is searched in the archive first, then the web, before the GM is asked or a guess is written; perf-audit is kept dormant, its method deleted with the Python engine
measured: unmeasured
first-audit: research-pass: its passes over the first thirty days after make research-open, each pass's sources kept; perf-audit: whether any task dispatched it since 2026-11-10
measurement: use: dev/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - research-pass is not a ledger check (its passes are the record's sources); perf-audit 9 rows, all before feature 444 T39 deleted its method; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: unbooked in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed) (the research switch is deferred)
last-audited: never
cadence-days: 30
covers: .claude/agents/research-pass.md
covers: .claude/agents/perf-audit.md
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. research-pass is refused while the research switch is deferred (RESEARCH_OK). perf-audit has nothing to run; the audit asks whether to delete its file.
