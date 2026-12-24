---
kind: adopted
title: the research-pass agent and the dormant perf-audit
for: a research question is searched in the archive first, then the web, before the GM is asked or a guess is written; perf-audit is kept dormant, its method deleted with the Python engine
measured: unmeasured
first-audit: research-pass: its passes over the first thirty days after research reopened (2026-11-26), each pass's sources kept; perf-audit: whether any task dispatched it since 2026-11-10
measurement: use: docs/records/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - research-pass is not a ledger check (its passes are the record's sources); perf-audit 9 rows, all before feature 444 T39 deleted its method; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: unbooked in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed) (research open since 2026-11-26T04:22:44Z, docs/settings/switches.json)
last-audited: never
cadence-days: 30
covers: .claude/agents/research-pass.md
covers: .claude/agents/perf-audit.md
covers: standing orders of .claude/agents/research-pass.md: make research-search run and every printed source that bears on the question opened, re-run under the same KEY until a batch adds nothing; make archive-find before a fetch; every web page through make source-pages and make source-outcome; the search made in Japanese, Chinese and English as the evidence needs; every source quoted verbatim, a translation marked; read-only
covers: standing orders of .claude/agents/perf-audit.md: dispatched, it says its targets are deleted and stops; the rest of its file still holds the deleted method (the explanation's control read first, the counterfactual run in detached worktrees, the review record written)
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. research-pass is refused while the research switch is deferred or its record is missing (RESEARCH_OK); research has been open since 2026-11-26. perf-audit has nothing to run; the audit asks whether to delete its file.

474 T24 read each file above whole on 2026-12-02 (T04 had written this entry from the descriptions and the ledger's rows): the `standing orders` covers lines are each file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.
