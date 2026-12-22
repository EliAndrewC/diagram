# `rust/gate/crates/measure_time/` - where tasks' time, turns and tokens went

Split from `measure`, which re-exports these modules and holds the command line, so that neither half's test build passes 1 GB of compiler memory.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `measure/task_time.rs`, `task_time/` | `make task-time`. `book.rs` and `book/` decide what a minute is booked to; `top.rs` and `beside.rs` are what is printed; `tiers.rs` reads batches; `compare.rs` is `make measure-compare`, `progress.rs` `make task-progress` |
| `measure/where_time.rs`, `where_time/` | `make where-time`: one feature's time by task |
| `measure/usage_log.rs` | the log of tokens and the weekly percentage, a line a finished task; its fields |
| `measure/usage_log/` | `report.rs` is `make task-time-turns-and-tokens`; `after.rs` the lines written later and `make usage-fill`; `read.rs` a task's transcripts; `activity.rs` what a turn was for; `weeks.rs` whose week a reading is; `sources.rs` tokens by hour |
| `measure/sampler.rs`, `sampler/` | the memory and load sampler (`make sampler-start`, `make sampler-report`); `adjust.rs` steps the builder count, `pss.rs` reads each tree's memory |
| `measure/feature_report.rs`, `task_phases.rs` | `make feature-report` |
| `measure/figures.rs`, `spent.rs`, `prompt_head.rs`, `regressions.rs` | `make figures`, `make spent`, `make prompt-head`; defects filed for each task landed |
| `measure/events.rs`, `lean.rs` | the event logs read, and read fast |
