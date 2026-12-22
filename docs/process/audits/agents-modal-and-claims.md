---
kind: adopted
title: the pop-up and research-claims check agents
for: a map's pop-up says only what the research supports and the engine's claims match the code, with triage sending on only what a change bears on
measured: 2026-12-01
measurement: use: docs/records/review-ledger.md, 2026-08-26 to 2026-12-01 (rows per agent, one row a finding) - impl-drift 1,337, modal-depiction 473, modal-research 238, modal-form 223, claims-triage and modal-triage none apart; whether each pass caught what the author missed is the ledger's `author had missed?` column, not yet totaled per agent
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
covers: .claude/agents/process-drift.md
covers: standing orders of .claude/agents/modal-depiction.md: the bundle's MANIFEST read once with its inlined files and glyph.png; the earlier rounds read first; three verdicts on every dispatch (COVERAGE, TRUTH, LINKS); a counts line, then three sections; an EDIT block a rewording finding, an absence quoted verbatim; an unanswerable ask filed in the fixed row form
covers: standing orders of .claude/agents/modal-form.md: the bundle's MANIFEST read once with the guidelines; the earlier rounds read first; every form rule judged (M1-M13 and M16-M20, or P1-P4 and P8); each barred phrase and the word count of the prepass ruled; each labeled drawing item ruled; an EDIT block a FIX
covers: standing orders of .claude/agents/modal-research.md: the bundle's MANIFEST read once; record/ grepped, never read whole; the earlier rounds read first; three verdicts (ACCURACY, REFERENCES, GAPS); every About statement and guess checked against its entry; each ranked GAPS candidate grepped; an EDIT block or EDIT: none a finding
covers: standing orders of .claude/agents/modal-triage.md: the bundle alone read; rules (A)-(D) applied a pop-up and a page at a time, naming any it is unsure of; a reply of TOUCHES lines or NONE only, recorded by make modal-triaged
covers: standing orders of .claude/agents/claims-triage.md: the bundle alone read; each claim weighed against every changed, new or removed block or code hunk, naming any it is unsure of; a reply of TOUCHES lines or NONE only, recorded by make claims-triaged
covers: standing orders of .claude/agents/impl-drift.md: the claims bundle and each cited question file read once; one VERDICT line for every claim key; each DRIFTED names fix: claim or fix: code and an effect; each filed departure re-judged in three steps; the UNCLAIMED decisions listed a unit; reads batched in one message; recorded by make claims-checked
covers: standing orders of .claude/agents/process-drift.md: the process claims bundle and each cited ident's decision.md and ident.json read once; one VERDICT line for every claim key, IN-STEP, DRIFTED, MISLABELED or CANNOT-TELL; each DRIFTED names fix: claim or fix: code and its effect; a converted ident's old decision.md and history.md read first, its fix: code naming what decided it (500 T98); recorded by make claims-checked KIND=process (479 T15, impl-drift's shape)
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. The claims switch is at `report` (feature 445): a finding is listed, not refused. The triage agents came of the cost of sending every claim on (feature 430 T06, D6; TRIAGE_SKIP_MAX).

474 T24 read each file above whole on 2026-12-02 (T04 had written this entry from the descriptions and the ledger's rows): the `standing orders` covers lines are each file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.
