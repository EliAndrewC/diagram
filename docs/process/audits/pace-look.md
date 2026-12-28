---
kind: adopted
title: every four hours the finished tasks are held against what their changes needed, and one agent judges what is past its limit
for: what slows the builders is found and mended within hours, with the GM not asking
measured: 2026-12-28
measurement: the answers in l7r-lane/pace.jsonl from 2026-12-26T16:38Z to 2026-12-28T02:23Z, counted by their first word - 11 looks answered, 104 answers - 39 NOTE (an open task holds it), 32 CHANCE, 18 TASK (filed), 15 with no answer. Whether what was filed made the builders quicker is not measured
command: make pace-report
falsifier: a slowdown the GM or the session finds by hand that no look named, or looks whose answers lead to nothing
threshold: one such slowdown, or over half the answers of ten looks CHANCE or none (GUESS)
cost: one low-priority reading of the logs every four hours, building nothing, and one Opus agent where a figure is past its limit (10 of them took 0.1 to 19.3 minutes, 5.5 at the median, from pace-asked to pace-closed in l7r-lane/lane.jsonl)
last-audited: never
cadence-days: 14
covers: .claude/agents/pace-look.md
covers: FIRST_S
covers: BACK_S
covers: FLOOR_S
covers: LATE_S
---

S1927; the rule is `TARGET_TIME_RATCHETED.finished_tasks_looked_at`, and what was weighed stands in that decision's `history.md`. The limits
of the figures are in `.settings/pace.json`, each with its reason.

The bounds beside them, in `rust/gate/crates/pace/src/` but for the last:

- `FIRST_S`, 4 hours: what a look with none before it covers, the same as the time between two.
- `BACK_S`, one day, a GUESS: how far before the last look a line is still read, for a task begun before it. Too short where a task's early builds are missed.
- `FLOOR_S`, 60 s, a GUESS (`pace/slower.rs`): a crate whose tests take less is never named as grown slow.
- `LATE_S`, three looks, a GUESS (`lane_dispatch`'s `dispatch/run/pace.rs`): starts that left no row for so long are filed as a task.
