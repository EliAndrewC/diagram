---
kind: adopted
title: a procedure task's close-out dispatched once - the close-out-cycle agent
for: the coordinating session spends one dispatch and one wake on a conversion task's close-out, not its turns, because a defined agent runs the close-out's dispatches and records and returns one line
measured: unmeasured
measurement: none yet - the before is trial 4's close-out, about 25 main-session turns (485 T56's task line, the session's count of 2026-12-15); the after is 485 T57's close-out, the first run by this agent, its main-session turns read from the coordinator's transcript
first-audit: 485 T57 (citation trial 5), the first close-out this agent runs: the main-session turns its close-out cost, read from the coordinator's transcript, against trial 4's about 25
command: make rust-test CRATE=rust/gate/crates/reviews ONLY="reviews::wait_reply::tests" (the six close-out forms and the agent file's waits); make rust-test CRATE=rust/guard ONLY="guards::spec_commit_hooks::swept::tests" (its uncommitted edits held from the session's broad add)
falsifier: a close-out-cycle dispatch that ends STOPPED and the session runs the close-out by hand after it, or the session's turns per close-out not falling below trial 4's about 25
threshold: two hand-run close-outs after a STOPPED line in a week (a GUESS); more than 5 main-session turns per close-out (a GUESS); its opus at medium effort is a GUESS tier, unmeasured
cost: per close-out one more agent (opus, medium) whose context holds the close-out agents' replies; those agents' own cost unchanged
last-audited: never
cadence-days: 14
covers: .claude/agents/close-out-cycle.md
covers: standing orders of .claude/agents/close-out-cycle.md: each nested reply waited on in its own turn by make wait-reply in its agent's form (process-format, decision-quiz, claims-triage, process-drift, round-arbiter, builder, verdict-apply; 160 s a call); process-format under its stopping rule, a fix round the verdict-apply step first (485 T132), a filed task and a briefed builder for what it sets aside; the quiz, the triage, process-drift, make procedure-close, the ledger rows by make ledger-owed AGENT= COMMIT=, the figures file committed alone, make file-staged COMMITTED=1; a one-line return
---

485 T56. The GM, 2026-12-15 (`specs/485-task-procedures-by-kind/request.md`, "the close-out run in a subagent"): "Why am I
seeing so much chatter in the main session? ... why is that not happening in a subagent?" - citation trial 4's close-out took
about 25 main-session turns of dispatch, record and narration (the task line's count). The shape is `spec-cycle`'s and
`tier-cycle`'s (`review-cycle-agents.md`): a defined agent dispatches and waits in its own turn, judging nothing itself.

Weighed and not taken: a Workflow script (a fix round's builder brief and a refusal's reading need an agent's judgment, which a
script cannot hold); one generic `make wait-reply` form for any final message (an agent stopped on background work of its own
sends an interim message first, so each form closes only on its agent's own reply line).

Known limit: a second close-out-cycle on the same task while one runs is not refused, as a second spec-cycle on a feature is
(485 T63).
