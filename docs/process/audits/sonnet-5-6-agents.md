---
kind: adopted
title: Sonnet 5.6 for the agents that follow a procedure
for: which agents run on Sonnet 5.6 - the rows of .settings/agent-models.json, set by make agent-model
measured: 2026-12-28
measurement: docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6/results.md - the plan review passed 9 of 9 runs at 37% less price; note-mark-check missed one edge item in 3 of 4 runs, inside the bars; builder-step-check failed, and passed once its questions were put anew (S2625); nine live desk runs held nothing wrong
command: scripts/gates/l7r-gate.sh measure model-trial (prepare, run); the cases and the key beside results.md
falsifier: a plan review on Sonnet that clears a plan whose gap a later reader finds, or a desk run that did harm
threshold: under 5% of serious faults missed and under 20% of edge cases, false alarms alike (CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial)
cost: a fault let through on the cheaper model
last-audited: 2026-12-28
cadence-days: 30
---

- **Taken**: `session-desk` stays on Sonnet; the plan review of a section went there on 2026-12-28 ahead of more cases, as `plan-review`, at the GM's word
  (S2609); S2645 reads what it lets by.
- **Taken**: `note-mark-check` and `builder-step-check` stay on Sonnet too (S2610), the first by the GM's bars, the second on S2625's 15 steps.
- **Not tried**: `pace-look`, which acts on the live lane and whose work is finding causes.
