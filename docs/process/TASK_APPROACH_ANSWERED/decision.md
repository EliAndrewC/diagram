# TASK_APPROACH_ANSWERED: a task's approach is answered before its tick, and again after a trigger

## The decision

A plan that opts into the Approach checklist answers every item of its part A for each task before that task is ticked, and answers the part a trigger names again after the trigger fires, so a session asks in time where each constraint it works under comes from.

## Its guards

| rule | mechanism |
|---|---|
| **a task's approach is answered before its tick, and again after a trigger** (feature 385 T02, plan D8 and D9; the GM 2026-10-17: sessions spent hours defending numbers nobody had researched, because nothing made them ask in time where a constraint came from). A plan that opts in (`**Approach checklist**: <path>`) has a `### Txx Approach` block per task answering every numbered item of the checklist's part A, and `make tick` refuses a task whose block is missing or short, naming the numbers. A trigger - a round-arbiter ruling on an `hour:` or `red-gate@` trigger, a cohort seed failing that passed at its baseline on main, a task's Decisions block re-reviewed after a CLEAR and changed by more than a typo - writes `<git dir>/approach-owed.json` and its message names the part owed; the tick refuses until a block of that part stamped at or after it answers every item. No escape: the answer is a few lines in the plan | [`l7r-gate plan approach`](../../../rust/gate/crates/plan/src/plan/approach.rs), called by `l7r-gate tick` (`rust/gate/crates/task_tick/src/tick/refusal.rs`), `rust/gate/crates/arbiter/src/arbiter/commands.rs` (`make arbiter-ruled`), `scripts/measure/cohort_known.py` (`make cohort`) and `plan_gate.record_blocks`; `tests/tooling/test_approach_gate.py` |
