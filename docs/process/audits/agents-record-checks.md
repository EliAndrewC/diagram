---
kind: adopted
title: the research record's check agents
for: each research page, note and source write-up is checked for readable sources, verbatim quotes, fit to the setting, its casual reader's form and its translations before it stands in the record
measured: 2026-12-01
measurement: use: docs/records/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - source-reader 1,404, record-format 886, source-applicability 795, quote-check 767, translation-check 398, intro-check 111, entry-drift 13, record-style 1 (plus its first-use rows), size-exception and source-filter none; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
command: make review-yield (each check's passes, findings acted on and author-missed, hours and tokens, from the ledger)
falsifier: an agent whose findings are mostly dismissed, or that never catches what the author missed, over its last 30 passes
threshold: fewer than 1 in 10 passes with an author-missed finding acted on, or more than half its findings declined (GUESS)
cost: one agent a unit on Sonnet or the pinned tier; unbooked in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed) (research open since 2026-11-26T04:22:44Z, docs/settings/switches.json)
last-audited: never
cadence-days: 30
covers: .claude/agents/quote-check.md
covers: .claude/agents/source-reader.md
covers: .claude/agents/record-format.md
covers: docs/process/reviews/record-checks-dispatch.md
covers: .claude/agents/record-style.md
covers: .claude/agents/intro-check.md
covers: .claude/agents/translation-check.md
covers: .claude/agents/entry-drift.md
covers: .claude/agents/size-exception.md
covers: .claude/agents/source-applicability.md
covers: .claude/agents/source-filter.md
covers: standing orders of .claude/agents/quote-check.md: make quote-verbatim's report read first; the cached pages before any WebFetch, a residue URL fetched once, one try a host; three verdicts a footnote; five note-form defects checked; the unfootnoted assertions listed a section; the earlier rounds first; an EDIT block a finding; an OUTSIDE THE CHANGE section
covers: standing orders of .claude/agents/source-reader.md: the saved pages grepped first and a window read; the archive before a host that refused; at most three URLs an item and one try a host; the verbatim passage asked for; a fixed block an item and a summary table; the earlier rounds first; reads batched in one message
covers: standing orders of .claude/agents/record-format.md: the bundle read once; every word of the prepass's list ruled; the glossary looked up through its variants index; each section judged on three lists (VOCABULARY, SESSION NOTE, HISTORY); an EDIT block a finding; the earlier rounds first; an OUTSIDE THE CHANGE section
covers: standing orders of .claude/agents/record-style.md: the bundle alone read; every lead line the prepass lists ruled; the section judged on research/STYLE.md rules 1 to 12; a merge's lost items audited; the glossary variants grepped before a tooltip call; an EDIT block a finding; the earlier rounds first; an OUTSIDE THE CHANGE section
covers: standing orders of .claude/agents/intro-check.md: the bundle alone read; the earlier rounds first; NEEDS-INTRO and INTRO-FIX findings only, each with an EDIT block or EDIT: none; an OUTSIDE THE CHANGE section
covers: standing orders of .claude/agents/translation-check.md: the bundle and translations.txt alone read; each pair judged; both texts quoted with a proposed rendering; an EDIT block or EDIT: none a finding; the earlier rounds first; an OUTSIDE THE CHANGE section
covers: standing orders of .claude/agents/entry-drift.md: the bundle read once; a verdict a pair; the Note and Caveat clauses checked for a moved finding; an EDIT block a DRIFTED finding; the earlier rounds first; reads batched in one message
covers: standing orders of .claude/agents/size-exception.md: the prose file read whole, its notes only where a split needs them; every split along the topics and every lossless cut tried; the proposed limit checked as the present size plus a modest margin; the fixed reply form
covers: standing orders of .claude/agents/source-applicability.md: the bundle read once, the variant index and saved pages grepped; each source opened on the web, one try a host, its kind, authors, date, place, era, scale and method established; a verdict for each use; the write-ups and tags judged; an EDIT block a write-up fix; a fixed order and a summary table with the refused hosts
covers: standing orders of .claude/agents/source-filter.md: every file the MANIFEST names read whole, in order; four threshold tests a page; verdicts.jsonl written with a line for every id; a one-line reply; no web fetch
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Their occasions are docs/process/reviews.md's and make record-owed's; each reads a bundle (check-bundle guard). Their standing orders are their files' own. Research has been open since 2026-11-26.

474 T24 read each file above whole on 2026-12-02 (T04 had written this entry from the descriptions and the ledger's rows): the `standing orders` covers lines are each file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.
