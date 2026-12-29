# `rust/gate/crates/lane_dispatch/` - the agents the lane starts

Builders, reviewers and fix-ups started, ended and briefed again by the runner; a repair closed; the tier review's bundle and record.

A module of `dispatch/` is named in the list below the table instead.

| crate | look here when | builds on |
|---|---|---|
| `lane_dispatch` | an agent started, ended or not; `make repair-moot`; `make tier-review` | `Cargo.toml` |
|  | `offer.rs`: the work a free tree would be offered, and the wake where nobody takes it |  |
|  | `moves.rs`: what the runner does between batches |  |
|  | `moot.rs`: `make repair-moot`, what it accepts as evidence; `moot/carried.rs` its `BY=`, `ruled.rs` its `RULING=`, `cited.rs` a commit that cites the ruling; `on_main.rs` and `duplicate.rs` the repairs the runner closes itself |  |
|  | `project_work.rs`: what the project runs beside the builders, asked of the programs in `.settings/project/lane.toml` |  |
|  | `review.rs`: the tier review's bundle and record; `review/procedure.rs` the changes it leaves out |  |
|  | `review/carry.rs`: its findings filed as tasks; `own.rs` those filings committed alone |  |
|  | `review/at_once.rs`: `make task-add` in the coordinator's tree, put onto `staging` at once |  |
|  | `review/setting.rs`: a setting's commit put onto `staging` by the command that made it (`make tiers SET=` and the switches) |  |

The modules of `dispatch/`:

- a batch's agents: `dispatch.rs` its review and fix-up check, `builder.rs` its fix-up builder, `builder/tier.rs` promotion's repair builder,
  `builder/wound.rs` a fix-up owed under a wind-down.
- the pool's builders, from the run list (`make pool-run`) or the ranking: `run.rs` the walk, and which runner makes it. Under `run/`, why a
  task is not started: `built.rs`, `early.rs`, `sized.rs`, `refused.rs`, `soft_cap.rs`, `places.rs` (the count), `empty.rs` (the places a sweep left empty, on the log); how it starts: `launch.rs`, `one_path.rs`, `stopped.rs`, `resume.rs`; how it ends: `report.rs`, `handed_off.rs`, `stop.rs`
  (`make run-stop`), `restart.rs` (the restart reviews); `misses.rs` the daily helper that answers the GM's corrections, `complaints.rs` their complaints carried on, `pace.rs` the look at finished tasks and its reader, `trials.rs` the look at a setting's trial, `priced.rs` each feature's spend held to its price (`make work-price`); the list itself: `dry.rs`, `short.rs` (designated work running short, and a later task that serves its goal), `landing.rs`;
  and `tools_red.rs`, the one repair opened where `develop`'s shared tools do not build.
- an agent ended: `finished.rs` on its final message, `reap.rs` when it outlives its work, `silent.rs` when it says nothing. `alone.rs` keeps
  one builder to a tree.
- `account.rs` and `account/spend.rs` the account a builder is billed to; `effort.rs` the effort it is started at, `model.rs` the model; `respawn.rs` the coordinating session restarted onto an update.
- `capped.rs`: the `python3` and `grep` of a light builder, held to a bound of memory.
- `disk.rs`: the hourly disk sweep started, by either runner; `git_cleanup.rs` git's own cleanup, once a night.
