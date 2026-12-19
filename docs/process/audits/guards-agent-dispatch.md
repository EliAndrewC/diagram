---
kind: adopted
title: the guards on agent and workflow dispatches
for: every dispatch states its model, repeats no large block, reads a bundle, follows its round rule, pairs a review with its gate and never runs against a tree an engine edit moves under it; a Workflow's agents meet the same guards
measured: 2026-12-02
measurement: use, not yet benefit: make audit's guard firings, ~/.claude/guard-log/ from 2026-08-30 to 2026-12-02 (153,688 rows, the test fixtures' 4,446 left out) - agent-model blocked 6, permitted 28,259; agent-prefix blocked 111, escaped 1,179 (91%); workflow blocked 25, escaped 1 (4%); check-bundle blocked 940, escaped 924 (50%), permitted 15,768; checks escaped 329 (100%, it refuses only a write-back); review-round rewrote 461, blocked 116, escaped 112 (49%); pair blocked 880, refused 183, escaped 843 (49%); engine-freeze blocked 32. The minutes each call costs are not booked by make task-time (a hook's latency has no category of its own), so the time side is unmeasured
command: make audit (the Guard firings section); make guard-log GUARD=<name> for each; bash tests/hooks/test-<name>-hooks.sh
falsifier: it refuses correct work (a firing a reader of the guard log judges wrong), or its escape is taken as routine instead of the work it asks for
threshold: an escape rate past 50% over the thirty days before the audit, or one firing on correct work a month that a test does not already pin as fixed (GUESS)
cost: one hook call on each tool call its matcher names (scripts/hooks/l7r-guard.sh, one process); a refusal costs the session a turn; unbooked by make task-time
last-audited: never
cadence-days: 30
covers: rust/guard/session/src/guards/agent_model_hooks.rs
covers: rust/guard/session/src/guards/agent_prefix_hooks.rs
covers: rust/guard/session/src/guards/workflow_hooks.rs
covers: rust/guard/tree_rules/src/guards/check_bundle_hooks.rs
covers: rust/guard/tree_rules/src/guards/checks_hooks.rs
covers: rust/guard/session/src/guards/review_round_hooks.rs
covers: rust/guard/run_state/src/guards/pair_hooks.rs
covers: rust/guard/run_state/src/guards/engine_freeze_hooks.rs
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. A check that reads the repository instead of a bundle loads about 28,000 tokens of CLAUDE.md files (feature 250 research R1); a repeated prompt block is paid again on every launch (feature 383). FIRST AUDIT OWED: agent-prefix (91%) is past the threshold with 1,179 escapes; a builder brief repeats a standing block by design (scripts/container/builder-brief.md keeps it under 2,000 characters for that reason), so the audit reads which dispatches escape and whether that kind should pass without the escape.
