# `rust/gate/crates/measure_where/` - where a feature's time went, and what every report of time reads

The lowest of the crates of time: the sessions' reports and the hand-in read it and not the task times, so what they need of those stands here.
Paths are under `src/`.

| file | look here when |
|---|---|
| `measure/where_time.rs`, `where_time/` | `make where-time`: one feature's time by task; `columns.rs` pairs the runs, `spent.rs` their tokens, `kept_rows.rs` what is read of a transcript and kept beside it |
| `measure/feature_report.rs`, `task_phases.rs` | `make feature-report` |
| `measure/regressions.rs` | defects filed for each task landed |
| `measure/filing_labels.rs`, `filing_look.rs` | `make filing-labels`: how rightly new tasks are typed; when the next look is due |
| `measure/events.rs`, `lean.rs` | the event logs read, and read fast; `events/stored.rs` keeps a long report's lines in a file, not in memory |
| `measure/spec_figures.rs` | the `measure spec` commands: a past feature's file found, its figures written beside the command that takes them again |
| `measure/shared.rs`, `shared/` | what the task times share: `cats.rs` a run's or an agent's category, `program.rs` a command's, `held.rs` the pool's holds, `ticked.rs` a task ticked, `asked.rs` the `SINCE=last` marker, `samples.rs` the sampler's files |
