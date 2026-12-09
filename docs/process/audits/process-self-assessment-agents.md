---
kind: adopted
title: the self-assessment run's two agents - the process-measurer and the process-assessor - and the round arbiter on an author-assessor dispute
for: a process decision's self-assessment is measured by one agent and judged blind by another on those figures alone, and a back-and-forth between the author and the assessor that does not settle is ruled once, bindingly
measured: unmeasured
first-audit: the first real self-assessment runs (none today) - per run each agent's tokens and minutes, the items returned NEEDS-MEASUREMENT and whether the measurer's second pass settled them, the items the assessor and the author differed on, how many disputes settled within the cap and how the arbiter ruled the rest
measurement: none yet; the mechanism is tested on fixtures alone (`make rust-test CRATE=rust/gate/crates/checks ONLY=checks::process_self_assessment`): a dispute's rounds, the ask at round 3 through a stand-in `make arbiter-ask`, and a stand-in ruling recorded
command: make self-assessment-bundle ROLE=measurer|assessor; make self-assessment-close; make self-assessment-dispute; the findings counted from each run's findings.jsonl by kind
falsifier: over the first 10 runs, an assessor that returns more than half its items NEEDS-MEASUREMENT (the measurer's figures do not serve it), or differs from the author on no item in any run (it is not judging independently); or more than 1 dispute in 3 reaching the arbiter (the cap is too low or the two talk past each other)
threshold: half NEEDS-MEASUREMENT, no difference in 10 runs, 1 in 3 disputes arbitrated - all GUESSES; DISPUTE_CAP 2 rounds a GUESS (plan D21); sonnet at medium for the measurer and opus at high for the assessor GUESS tiers, no other tried
cost: one sonnet agent at medium effort a measuring pass and one opus agent at high effort a run's assessment or a dispute round; a round-arbiter dispatch a dispute past the cap; run only when a decision's self-assessment is due
last-audited: never
cadence-days: 30
covers: .claude/agents/process-measurer.md
covers: .claude/agents/process-assessor.md
covers: DISPUTE_CAP
covers: standing orders of .claude/agents/process-measurer.md: the bundle read once, whole; each recorded command run read-only; each figure written to figures.md with its method and output, added to what stands; a figure not had written NOT MEASURED, never estimated; no verdict or judgment written
covers: standing orders of .claude/agents/process-assessor.md: the bundle alone read, never author.md; no measuring; each item one verdict with what backs it, NEEDS-MEASUREMENT where the figures do not settle it; the open question answered; make self-assessment-check and make self-assessment-close the only Bash; a dispute round ruled again on the same figures and recorded by make self-assessment-dispute BY=assessor
---

479 T10 (spec FR-026, FR-027, SC-019, SC-020; plan D18, D21). The GM, 2026-12-07: "one way to avoid both extremes might be to have
two DIFFERENT subagents: one which gathers the metrics and then a different one that makes the assessment", and "we probably need
an arbiter to resolve the back and forth".

Weighed and not taken: `measure-reader` as the measurer (its input is any files a prompt names; the measurer's is a decision's
recorded commands and the checklist's evidence requirements with no expected answer - FR-020's test for a new agent, D18); a new
arbiter for disputes (the existing `round-arbiter`, asked through `make arbiter-ask`, FR-027).
