---
kind: adopted
title: the standing orders the agent files share
for: the steps many agent files order on every dispatch - read the bundle and nothing else, read the earlier rounds first, open with a counts line, end a finding with an EDIT block, record the verdict itself, pass the paired gate first, wait in its own turn, the opus tier - each keep their tokens and minutes because they buy a cheaper or more correct round
measured: unmeasured
first-audit: per agent, from docs/records/review-ledger.md's review-cost cells and make review-cost, the tokens and minutes a dispatch spends against its findings acted on (make review-yield); for one shared order at a time (the earlier-rounds read, the counts line, the opus tier), a trial on ten past bundles with the order and without it, each finding compared
measurement: read 2026-12-02 by 474 T24: all 32 files under .claude/agents/ read whole (three Sonnet readers, read-only, each listing its files' standing orders that cost time or tokens); each file's own orders are a covers: line in the entry that covers the file (agents-map-reviews.md, agents-modal-and-claims.md, agents-record-checks.md, agents-research-and-dormant.md, agents-process-judges.md, review-cycle-agents.md, coordinator-guard.md); this entry holds the orders they share, counted from those readings
command: make review-cost; make review-yield; grep -l '<the order's wording>' .claude/agents/*.md for which files still order it
falsifier: a shared order whose removal, in a trial on past bundles, loses no finding an author missed and saves tokens; or the opus tier matched by sonnet on the same bundles
threshold: a trial on ten bundles where dropping the order loses no acted-on finding and saves more than 10% of the dispatch's tokens (GUESS)
cost: each order's reading and output tokens on every dispatch of every agent that holds it; the opus tier's price over sonnet on 29 of the 32 files
last-audited: never
cadence-days: 30
covers: standing order: a bundle read once and nothing in the repository (modal-depiction, modal-form, modal-research, modal-triage, claims-triage, impl-drift, record-format, record-style, intro-check, translation-check, entry-drift, source-applicability, source-filter, round-arbiter, message-check, work-budget, and spec-fidelity on a bundle)
covers: standing order: the earlier rounds and the change-since-round pairs read before the artifact (modal-depiction, modal-form, modal-research, intro-check, translation-check, record-format, record-style, quote-check, source-reader, entry-drift)
covers: standing order: the reply opens with a counts line, a passed item one line (modal-depiction, modal-form, modal-research, intro-check, translation-check, record-format, record-style, quote-check, source-reader, source-applicability, entry-drift, impl-drift)
covers: standing order: each rewording finding ends with an EDIT block for make apply-edits, or EDIT: none with its why (modal-depiction, modal-form, modal-research, intro-check, translation-check, record-format, record-style, quote-check, source-reader, source-applicability, entry-drift)
covers: standing order: a finding outside the change is filed under OUTSIDE THE CHANGE with its effect, or NOTED, NOT FILED (modal-depiction, intro-check, translation-check, record-format, record-style, quote-check, impl-drift)
covers: standing order: every known read, grep and fetch sent in one message (spec-fidelity, spec-fidelity-verify, escalation-check, round-arbiter, impl-drift, source-reader, building-review, entry-drift, spec-amend, perf-audit)
covers: standing order: the paired gate printed green first and re-run before the verdict, else NOT-REVIEWABLE (building-review, settlement-review, glyph-check, size-audit, fix-check)
covers: standing order: the agent records its own verdict (make review-verdict, make claims-checked, make claims-triaged, make modal-triaged, make arbiter-ruled, make guard-messages, make plan-verdict, make tier-review DO=record)
covers: standing order: the archive or the cached pages before the web, one try a host (quote-check, source-reader and source-applicability; research-pass the archive first)
covers: standing order: a nested agent or a long job waited on in the agent's own turn (spec-fidelity, spec-fidelity-verify by timeout 170 tail; spec-cycle by make wait-reply, tier-cycle by make tier-review DO=reply, 160 s a call)
covers: standing order: a fixed reply form, any other line refusing the reply where a tool reads it (modal-triage, claims-triage, round-arbiter, message-check, spec-cycle, tier-cycle, and the map reviews' blocks)
covers: standing order: the opus tier pinned in the front matter on 29 of the 32 files (sonnet on settlement-review, message-check and fix-check; spec-fidelity and source-applicability at high effort)
---

474 T24, written 2026-12-02 (agenda item 13's second source: the agent files' standing orders, which T04 wrote from each
file's description line). The lists of agents in each line are the readers' findings for that order; an order one agent holds
alone is in that agent's own covers: line, not here. `perf-audit` is dormant: its file still orders its deleted method, which
`agents-research-and-dormant.md`'s first audit weighs for deletion.
