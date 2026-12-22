# `rust/gate/crates/lane_dispatch/` - the agents the lane starts

Builders, reviewers and fix-ups started, ended and briefed again by the runner; a repair closed; the tier review's bundle and record.

What each crate builds on is in `rust/gate/CLAUDE.md`. How a module works, and why, is its head comment: a new module gets one row here, of one
line, and its account goes there. A row on `dispatch/` goes in the part below.

| part | its rows |
|---|---|
| this file | every other row |
| [`guide/01-dispatch-rows.md`](guide/01-dispatch-rows.md) | the changes made to the `dispatch` modules (`dispatch.rs`, `dispatch/`), a task a row |

| crate | look here when | builds on |
|---|---|---|
| `lane_dispatch` | an agent started, ended or not; `make repair-moot`; `make tier-review` | `Cargo.toml` |
|  | `offer.rs`: the work a free tree would be offered, and the wake where nobody takes it |  |
|  | `moves.rs`: what the runner does between batches |  |
|  | `moot.rs`: `make repair-moot`, what it accepts as evidence; `moot/carried.rs` its `BY=`, `ruled.rs` its `RULING=`, `cited.rs` a commit that cites the ruling; `on_main.rs` and `duplicate.rs` the repairs the runner closes itself |  |
|  | `review.rs`: the tier review's bundle and record; `review/procedure.rs` the changes it leaves out |  |
|  | `review/carry.rs`: its findings filed as tasks; `own.rs` those filings committed alone; `follow_ups.rs` the feature that takes a closed one's |  |
|  | `review/at_once.rs`: `make task-add` in the coordinator's tree, put onto `staging` at once |  |

The modules of `dispatch/`:

- a batch's agents: `dispatch.rs` its review and fix-up check, `builder.rs` its fix-up builder, `builder/tier.rs` promotion's repair builder,
  `builder/wound.rs` a fix-up owed under a wind-down.
- the run list (`make pool-run`): `run.rs` the walk. Under `run/`, why a task is not started: `built.rs`, `early.rs`, `sized.rs`,
  `refused.rs`, `soft_cap.rs`; how it starts: `launch.rs`, `one_path.rs`, `stopped.rs`, `resume.rs`; how it ends: `report.rs`, `stop.rs`
  (`make run-stop`), `restart.rs` (the restart reviews); the list itself: `dry.rs`, `landing.rs`.
- an agent ended: `finished.rs` on its final message, `reap.rs` when it outlives its work, `silent.rs` when it says nothing. `alone.rs` keeps
  one builder to a tree.
- `account.rs` and `account/spend.rs` the account a builder is billed to; `respawn.rs` the coordinating session restarted onto an update.
