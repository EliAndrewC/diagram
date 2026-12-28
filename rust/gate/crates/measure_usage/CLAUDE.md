# `rust/gate/crates/measure_usage/` - what each finished task took in tokens

The hand-in writes this log, so the crate reads neither the task times nor the sampler: an edit of theirs rebuilds no landing crate.
Paths are under `src/measure/`.

| file | look here when |
|---|---|
| `usage_log.rs` | the log of tokens and the weekly percentage, a line a finished task; its fields |
| `usage_log/report.rs`, `report/held.rs`, `report/memory.rs` | `make task-time-turns-and-tokens`; its short table; its memory columns |
| `usage_log/after.rs` | the lines written later, and `make usage-fill` |
| `usage_log/read.rs`, `activity.rs`, `parts.rs`, `phases.rs` | a task's transcripts; what a turn was for; the clock's parts; `parts/held.rs`, what held a task up and what ran beside it |
| `usage_log/weeks.rs`, `sources.rs` | whose week a reading is; tokens by hour |
