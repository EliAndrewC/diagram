---
kind: adopted
title: Sonnet 5.6 for the agents that follow a procedure
for: which agents run on Sonnet 5.6 - the rows of rust/gate/crates/checks/src/checks/documents/agent_models.rs
measured: 2026-12-28
measurement: docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-28/sonnet-5-6/results.md - the plan review passed 9 of 9 runs at 37% less price; note-mark-check and builder-step-check failed; nine live desk runs held nothing wrong
command: scripts/gates/l7r-gate.sh measure model-trial (prepare, run); the cases and the key beside results.md
falsifier: a plan review on Sonnet that clears a plan whose gap a later reader finds, or a desk run that did harm
threshold: every run finds every known finding and raises no false alarm (the Models tried rule, docs/process/feature-work/part-2.md)
cost: a fault let through on the cheaper model
last-audited: 2026-12-28
cadence-days: 30
---

- **Taken**: `session-desk` stays on Sonnet; the plan review of a section went there on 2026-12-28 ahead of more cases, as `plan-review`, at the GM's word
  (S2609); S2645 reads what it lets by.
- **Turned down**: `note-mark-check` and `builder-step-check` on Sonnet (S2610). A new model, or a check steadier run to run, would reopen it.
- **Not tried**: `pace-look`, which acts on the live lane and whose work is finding causes.
