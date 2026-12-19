---
kind: adopted
title: the work budget's leeway, growth and raise bands
for: a rebuilt stage lands within an estimate's band of its budget, grows no faster than n log n, and a raise past ten times takes the GM's words
measured: 2026-11-03
measurement: LEEWAY 2.0 and RAISE_CAP 10 are the GM's words of 2026-11-03 ("even twice as high", "an order of magnitude", 444 FR-022); GROWTH_CAP 1.15 (rubric S6, 20 to 80 households) and GROWTH_SLACK 0.05 (seed noise) are the rubric's; RUNS 3 (rustc/times.rs, best of three, T99's method; RUNS also names string constants), BAR 0.1 s (FR-008), CALIBRATION_N (ratchet.rs's calibration loop, 1,000 in tests) are methods, not knobs
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a stage held OVER that the GM then accepted, or one accepted at LEEWAY that a later audit found wasteful
threshold: one of either at a phase's landing (GUESS)
cost: make work-budget runs at a stage's landing; the work-budget agent: 238 ledger rows to 2026-12-01
last-audited: never
cadence-days: 30
covers: LEEWAY
covers: GROWTH_CAP
covers: GROWTH_SLACK
covers: RAISE_CAP
covers: RUNS
covers: CALIBRATION_N
covers: BAR
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/gate/crates/measure/src/measure/work_budget_review.rs, trials/src/measure/{budget_change,work_budget,work_budget_bundle}.rs, cohort/src/open_features/work_budget_view.rs, rustc/src/rustc/times.rs, tree/src/measure/ratchet.rs. Root CLAUDE.md, "Work budgets".
