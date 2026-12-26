# `rust/gate/crates/measure_time/` - where tasks' time went

It builds on `measure_where`, which holds the event lines and the names it shares (`shared.rs`: a run's category, the pool's holds, the
ticks). `measure_lane` and `measure` alone read this crate, so an edit here rebuilds none of the hand-in or the sessions' reports.
Paths are under `src/`.

| file | look here when |
|---|---|
| `measure/task_time.rs`, `task_time/` | `make task-time`. `book.rs` and `book/` decide what a minute is booked to; `top.rs` and `beside.rs` are what is printed; `prepared.rs` reads the logs' lines through files; `tiers.rs` reads batches; `compare.rs` is `make measure-compare`, `progress.rs` `make task-progress` |
| `measure/figures.rs`, `spent.rs`, `prompt_head.rs` | `make figures`, `make spent` (`spent/of_task.rs`: its `TASK=`), `make prompt-head` |
