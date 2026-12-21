# `rust/gate/crates/measure_time/` - the `measure_time` crate

The time half of the `measure` crate, a crate of its own since 477 T703 so neither half's test build passes 1 GB of rustc memory
(477 T664's fit: 0.22 GB + 11.8 MB per 1,000 lines; `measure` peaked at 1.14 GB whole). Its modules keep their paths under
`src/measure/`, and `measure` re-exports each (`measure::task_time` and its kin), so a caller's path reads as before; the command
line (`measure.rs`'s `cli`) stays `measure`'s. The index - every crate, what each builds on - stays `rust/gate/CLAUDE.md`; a path a
row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `measure_time` | `measure task-time`, `where-time`, `feature-report`, `task-progress`, `figures`, `spent`, `sampler`'s modules and the event lines they read (`events.rs`, `lean.rs`, `task_phases.rs`, `regressions.rs`), moved from `measure` by 477 T703; | core, tree, trials, reviews |
|  | `measure spent` (`spent.rs`, `make spent TRANSCRIPT=`, 477 T165, first built as 484 T09: a pass's spent tokens - its transcripts' assistant records folded by message id through `model_trial::fold_usage`, input + cache creation + cache read + output summed, one JSON line to stdout - 484 T01's `spent.sh` promoted); |  |
|  | `measure prompt-head` (`prompt_head.rs`, `make prompt-head TRANSCRIPT=`, 495 T51): each transcript's path and its task's first two lines, read past the workflow harness's frame (`l7r_base::harness`) - the close-out's figures step's reading of a dispatch's head |  |
|  | `measure sampler start|stop|status|run|report` (`sampler.rs`, `sampler/report.rs`, 451 T274: the clone's detached memory and load sampler behind `make sampler-start`, `sampler-stop`, `sampler` and `sampler-report` - one a clone by `l7r-sampler.pid` in the git common directory, a JSON line every `L7R_SAMPLE_S` seconds to `l7r-events/samples/mem-samples.jsonl` there, read from the cgroup's files and `/proc`; each sample naming the largest process outside the builds; the report a row for each count of pool trees held and of the code builders among them, with its hours, hand-ins a clock hour and slot-wait minutes a tree-hour (`sampler/report/beside.rs`, 461 T163), and over the hand logs of 2026-11-26 with `--log`; `docs/process/audits/memory-sampler.md`); |  |
|  | `measure compare` (`task_time/compare.rs`, `make measure-compare A= B=`, 461 T210: two windows of the task time breakdown side by side, each read by `task_time::figures`, the same gathering and booking as the report) and `measure census` (`census.rs`, `census/report.rs`, `make census SECONDS=`, 461 T210: 461 T162's live census of the compiler processes from `/proc`, a command that ends at its window, run with `run_in_background`); |  |
|  | `task_time/headless.rs` (477 T746): the lane runner's headless run-list builders, each its own session known by its transcript's first prompt (a brief's marker), its lines retagged with the brief's feature and task before the booking, its turns booked `builders:` and its segments the task's builder minutes (`book/window.rs`); |  |
|  | `usage_log.rs` (494 T86, T87): the usage log, `l7r-events/usage/usage.jsonl` in the git common directory, its fields in the file's header - `finished`, a finished task's line (the weekly percentage, its account, the task's turns and tokens and what they went on), written by `land`'s `hand_in/used.rs`; `moved`, the sampler's line without a task when the percentage moves; what cannot be read is `unknown`; |  |
|  | `usage_log/after.rs` (494 T87): the lines written after a hand-in - `sweep`, the sampler's, for a report or a close-out; `fill` and `cli`, `make usage-fill` (`measure usage-fill --root`), for the tasks with no line; `mended`, a repair's or a fix round's `for`; |  |
|  | `usage_log/sources.rs` (494 T84): the line of each finished hour, its tokens by source and model, written by `after.rs`'s `sweep` and `fill`; |  |
|  | `usage_log/weeks.rs` (497 T47): whose week a reading in the login's hook file is - each week (its reset time) to its account in `weeks.json` beside the log, seeded from the log by the most lines, a new week by the 7-day and one-running-week rules; the report's `week used, <name>` column an account; |  |
|  | `usage_log/report.rs` (494 T84): `measure task-time-turns-and-tokens`, the make target of that name, the report of the usage log, with the list prices its last table weighs by; |  |
|  | `sampler/pss.rs` (501 T12): each held tree's memory, a sample's `tree_pss` - the PSS of the processes whose cwd is in the tree, by its holder; |  |
|  | `usage_log/report/memory.rs` (501 T12): each task's tree peak and mean PSS from every kept samples file, the task table's last two columns and their p10, median, p90 and p99 over the window; |  |
|  | `usage_log/read.rs` (a task's transcripts, their turns and calls), `phases.rs` (the event logs' `Phase` lines since a time), `activity.rs` (a turn's class, its table in `docs/process/measurement/part-2.md`), `parts.rs` (the agents, the activity and the clock of a line) (494 T87); |  |
