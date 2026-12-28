---
kind: adopted
title: the guards that hold the GM's words and his copy
for: a feature, a budget change or a finding reaches or binds the GM only through the form he set: approval quoted, his words for a budget, an escalation check before a finding, his SOURCE blocks and his download list untouched
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - feature-approval blocked 50; budget-change blocked 4; source-block escaped 8 (100%: no refusal recorded, 8 escapes); download-copy no firing in the log; escalation armed 905, blocked 363, escaped 11 (3%), permitted 426. The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/shared/hooks/src/guards/feature_approval_hooks.rs
covers: rust/guard/tree_rules/src/guards/budget_change_hooks.rs
covers: rust/guard/tree_rules/src/guards/source_block_hooks.rs
covers: rust/guard/tree_rules/src/guards/download_copy_hooks.rs
covers: rust/guard/questions/src/guards/escalation_hooks.rs
covers: GM_CHARS
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. The GM's rulings each guard enforces are quoted in its module header (2026-10-10 on filing, 2026-09-12 on escalation, `GM_SOURCE_BLOCKS_UNEDITABLE` on SOURCE blocks). FIRST AUDIT OWED: source-block's 8 escapes and no block mean either nothing reaches it or every reach is escaped; download-copy has never fired - the audit reads whether each still guards a path that is written at all.

`GM_CHARS`, 3,000 characters, a GUESS (`escalation_hooks/lapse.rs`, S2255): how much of the GM's words, from their end, the read for an unmended lapse is given
(`GM_ESCALATIONS_FILTERED.lapse_mended`). Too few where a hold is wrong because what he asked stood earlier in his message.
