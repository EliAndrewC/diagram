---
kind: adopted
title: every step a builder pays for is listed with its cost, compared with the tree at each promotion and with the log once a day
for: a step is not added to every builder for a fault seen once, unweighed (BUILDER_STEP_WEIGHED; the GM 2026-12-23, RN-242)
measured: 2026-12-23
first-audit: the steps told of in the first week and what was done with each; the time one make builder-steps takes at a promotion
measurement: docs/process/BUILDER_STEP_WEIGHED/measurements/results/
command: make builder-steps; make builder-steps-cost DAY=<date>; make builder-steps-cost DAY=told
falsifier: a step in the builders that costs minutes a day and that neither the check nor the day's telling named; or a step told of day after day and left
threshold: one such step, or one told of on three days running (GUESS)
cost: at each promotion one run of a built program, and once a day a reading of the day's event logs, in the correctness tier's tree; in a builder one line of the log for each check that compiles nothing; an agent's reading for each step proposed
last-audited: never
cadence-days: 30
covers: builder-steps
covers: .claude/agents/builder-step-check.md
covers: PAST
covers: OVER_MIN
covers: OVER_GB_MIN
covers: GROWN
covers: SAMPLED_S
covers: OFTEN_MIN
covers: SLEPT_S
covers: WOKE_S
covers: RUNNING
---
What it does is `docs/process/BUILDER_STEP_WEIGHED/`; the questions are `docs/process/builder-step-checklist.md`.

`SAMPLED_S` = 10 s is no knob of its own: it is the memory sampler's interval (`EVERY_S`, `memory-sampler.md`), by which a day's
gigabyte-minutes are reckoned from its samples. Where the sampler runs at another interval, those figures are wrong by the same ratio.
