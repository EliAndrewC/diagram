# `rust/gate/crates/measure_usage/` - what each finished task took in tokens

The memory sampler writes this log; the crate reads neither the task times nor the sampler.
Paths are under `src/measure/`.

| file | look here when |
|---|---|
| `usage_log.rs` | the log of tokens and the weekly percentage, a line a finished task; its fields |
| `usage_log/report.rs`, `report/held.rs`, `report/memory.rs` | `make task-time-turns-and-tokens`; its short table; its memory columns |
| `usage_log/handed.rs` | the line of a task its hand-in ended, read from the pool's log |
| `usage_log/list_prices.rs` | the models' list prices, the one table, `lane_dispatch`'s key spending on it too; what an unlisted version is priced as |
| `usage_log/report/rate.rs` | `make week-usage`: the week's points risen an hour, old figures and set-back weeks told apart |
| `usage_log/report/spend.rs` | the points of the week a piece of work spent since a moment, for `make work-price` |
| `usage_log/report/token_spend.rs` | `make token-spend`: the hours' tokens by price, whoever paid; the starts on a key; tokens a point of the week |
| `usage_log/report/throttle_spend.rs` | `make throttle-spend`: the tokens in six builder-hours; the builders' hours are `at_work.rs`'s, of `lane_facts` |
| `usage_log/report/busy_spend.rs` | `make busy-spend`: the tokens of the six busiest hours, beside the lesser of two paces of work; a task's lines come from `pace`'s `changed.rs` |
| `usage_log/after.rs` | the lines written later, and `make usage-fill` |
| `usage_log/read.rs`, `activity.rs`, `parts.rs`, `phases.rs` | a task's transcripts; what a turn was for; the clock's parts; `parts/held.rs`, what held a task up and what ran beside it |
| `usage_log/weeks.rs`, `sources.rs` | whose week a reading is; tokens by hour, the short reads' from `short_reads.rs` of `lane_facts` |
