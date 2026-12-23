---
kind: adopted
title: the review loops dispatched once - the spec-cycle and tier-cycle agents
for: the coordinating session spends one dispatch and one wake on a spec amendment or a batch's tier review, not the loop's turns, because a defined agent runs the loop and returns one line
measured: 2026-11-29
measurement: two headless probes (claude -p with --agents, a defined agent whose tools were Agent and Read): a foreground nested Agent call returned its reply in the same turn (PONG) - a call seconds long, so this holds for a SHORT call only: the nested calls these agents make are MODE 4 and MODE 2 reviews of 5 to 18 minutes (464 T66), a subagent's foreground Bash call is moved to the background at 180 s (464 T83, T86), and of 191 foreground nested Agent calls over the last 600 subagent transcripts none ran past 62 s (lane-28's tier review f50, 2026-11-29, one scan of tool_use/tool_result timestamps), so whether a call past 180 s stays in the turn is UNMEASURED; a SendMessage to the nested agent resumed it but its reply came only as a later notice after the prober's turn had ended, the run timing out at 400 s - so each round's spec-amend is a fresh foreground dispatch, never a resumed one
command: make rust-test CRATE=rust/gate/crates/lane_dispatch ONLY="review::tests"; make rust-test CRATE=rust/gate/crates/lane_batch ONLY="run::tests::snapshot::review" (the owed lines and the DO=bundle and DO=fixed output name the tier-cycle prompt, the full commit in the check's); make rust-test CRATE=rust/guard ONLY=coordinator_hooks and bash tests/hooks/test-coordinator-hooks.sh (the spec refusal names the spec-cycle dispatch); make rust-test CRATE=rust/gate/crates/checks ONLY=checks::documents (both tiers pinned)
falsifier: a spec-cycle or tier-cycle dispatch that ends STOPPED and the session runs the loop by hand after it more than twice a week, or the coordinator's turns per amendment (from its transcript) not falling below the six of a hand-run loop, or a nested foreground Agent call (a review) past 180 s that ends as a background notice after the agent's turn instead of its reply in the same turn
threshold: three hand-run loops after a STOPPED line in a week (a GUESS); one nested review past 180 s ending as a background notice (it voids the one-dispatch premise: the agent's loop would end before its review's verdict); both agents' opus at medium effort is a GUESS tier, unmeasured
cost: per amendment or review one more agent (opus, medium) whose context holds the reviewers' replies; the reviewers' own cost unchanged
last-audited: 2026-11-29
cadence-days: 14
covers: .claude/agents/spec-cycle.md
covers: .claude/agents/tier-cycle.md
covers: WAIT
covers: standing orders of .claude/agents/spec-cycle.md: each nested reply waited on in its own turn by make wait-reply (160 s a call); spec-amend then spec-fidelity, one spec-amend resumed by SendMessage across the rounds (its wait given PRIOR=, a fresh dispatch with the verdict and the diff its fallback; 477 T390), at most five rounds; the ledger rows written by make ledger-owed; the task line aligned to the amendment; a one-line return
covers: standing orders of .claude/agents/tier-cycle.md: the reviewer waited on in its own turn by make tier-review DO=reply (160 s a call); exactly one spec-fidelity MODE 4, its reply saved whole; recorded by make tier-review DO=record or DO=fixed; a refused record one fresh dispatch, at most two; the ledger row written; a one-line return
---

464 T84. The GM, 2026-11-30, `specs/464-develop-to-main-tier/request.md`, "The GM, 2026-11-29 (evening): the develop-to-main promotion's time, and its low-hanging fruit", asking why the session still carried agent-waiting chatter and spec work that was no longer its job (`specs/464-develop-to-main-tier/request.md`, "The GM, 2026-11-29 (evening): the develop-to-main promotion's time, and its low-hanging fruit"). 461 T129's thin coordinator refused the session's spec edits but left it running the loop:
spec-amend, spec-fidelity, the verdict back, the verify round, the ledger rows, the task line - six turns and as many wakes a review.

Weighed and not taken: Workflows in `.claude/workflows/` in the shape of `check-wave` (the probe showed a defined agent may
dispatch agents, so the loop's judgment - read a verdict word, align a task line - can sit in an agent, which a script cannot do);
`SendMessage` to keep spec-amend's context across rounds (its reply arrives only after the dispatcher's turn ends).

Taken since, 477 T390 (the GM 2026-12-12, RN-187, `specs/477-lane-builder-followups/request.md`): the reason above fell with
468 T33's `make wait-reply`, which waits on the agent's transcript in the dispatcher's own turn; a resume appends to that same
transcript (451 T297's record, 130 resumes: the message a user turn in `subagents/agent-<id>.jsonl`, 0.2 s median, 19.3 s at
most), so `PRIOR=` skips the earlier reply still standing there. Before: a later round's fresh spec-amend ran a median 4.1
minutes (p90 7.5, 45 rounds, 2026-11-28 to 12-12, each agent's transcript first to last timestamp), and in the 27 that edited
with Edit or Write, 1.95 minutes of 4.09 on average (48%) passed before the first edit. After: the same span from the resume's
user turn to its reply, over the next cycles' later rounds. Both by
`docs/process/LATER_ROUND_READS_DIFF/measurements/2026-12-12/477-t390-spec-amend-rounds/rounds.sh` (`RESUMED=1` for the after), the before
saved beside it as `before.tsv`.

Measured since, 477 T391 (477 T389's after, the ask frozen at the cycle's start by `REQUEST_AT=<START>`): the first three frozen
cycles, all 485, took 3, 2 and 1 rounds and 12.7, 15.3 and 7.6 minutes from the first draft's reply to the last (483 T29-T31's
before: 5 rounds, 42.5 minutes); the request moved mid-run in the first two, no draft or judgment took the later words in, and
the reply named them each time. Kept, left for more data: three cycles of different size cannot tell the freeze's share from 477
T390's. `docs/process/LATER_ROUND_READS_DIFF/measurements/2026-12-12/477-t391-frozen-spec-cycles/record.md`, by `cycles.sh` beside it.

Known limit: `make ledger-owed WRITE=` writes every owed pass of the session under one description, so either agent writes rows
only where the passes listed are its own, and otherwise names them in its line for the session.

474 T24 read both agent files whole on 2026-12-02: the `standing orders` covers lines are each file's steps that cost a dispatch time or tokens, condensed; the orders several agents share are audited together in `agent-standing-orders.md`.
