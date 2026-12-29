# `rust/gate/crates/measure_session/` - what sessions, hooks and reviews cost

Split from `measure`, which re-exports these modules and holds the command line.
Paths are under `src/`.

| file | look here when |
|---|---|
| `measure/guard_log.rs`, `guard_log/` | `make guard-log`: the index a listing reads, and the packed days |
| `measure/event_log.rs`, `event_log/` | `event-log`: a hook's or the shell's event line written; `refile.rs` is `make events-refile`, lines moved to the feature they belong to |
| `measure/reads.rs`, `reads/rank.rs` | `make reads`: the bytes builders read of named files; with `RANK=1`, every `.md` file ranked over every agent |
| `measure/stepback_bundle.rs` | `make step-back`, the hourly checkpoint's bundle |
| `measure/tool_yield.rs`, `fix_yield.rs`, `review_yield.rs` | whether a tool, a fix or a review check changes anything |
| `measure/turn_time.rs`, `wave_report.rs`, `hook_output.rs` | time a turn by context size; a wave's cost; the bytes hooks add to a transcript |
| `measure/builder_context.rs` | `make builder-context`: the builders past the context cap by read bar, model and tree, and what is read after each refusal |
| `measure/builder_turns.rs` | `make builder-turns`: a fix builder's turns by phase, and the calls our own guards refused |
| `measure/standard_change.rs`, `standard_change/` | `make standard-change`: the standard 4-line change as filed, and each step's seconds of its runs |
| `measure/handover.rs` | `make coordinator-handover` |
| `measure/pre_review.rs`, `pre_review/` | `make pre-review-figures`: the builder pre-review trial (`BUILDER_PRE_REVIEW`) |
