# `rust/gate/crates/lane_batch/` - a batch's run

A batch carried, gated, its red placed, fixed up and landed. Forming one, and all that is a snapshot batch's own, is
`../lane_snapshot/CLAUDE.md`.

What each crate builds on is in `rust/gate/CLAUDE.md`. How a module works, and why, is its head comment: a new module gets one row here, of one
line, and its account goes there. A row on `run/` goes in the part below.

| part | its rows |
|---|---|
| this file | every other row |
| [`guide/01-run-rows.md`](guide/01-run-rows.md) | the changes made to the `run` modules (`run.rs`, `run/`), a task a row |

| crate | look here when | builds on |
|---|---|---|
| `lane_batch` | a batch's run, its fix-up, its halving, its ejections | `Cargo.toml` |
|  | `batch.rs`: which hand-ins one batch takes, and its id; `batch/chain.rs` a hand-in carried with those it is built on |  |
|  | `halve.rs`: which half of a red batch runs next; `left.rs` which changes are still to run |  |
|  | `eject_ask.rs`: `make lane-eject` |  |
|  | `built.rs`: the runner's tools built, and whether its build is the tree's |  |
|  | `fixup_carry.rs`: an ended batch's fix-up carried onto `staging`, or filed as a repair; `fixup_carry/onto.rs` its steps, `stands.rs` the hunks `staging` has already, `conflicts.rs` its conflicts, `scratch.rs` its git calls |  |

The modules of `run/`, by what went wrong:

- the run as a whole: `run.rs`'s head comment; `sets.rs` and `sets/step.rs` which set runs next; `carry.rs`, `attempt.rs`, `landed.rs` its
  steps; `names.rs` a batch of several features. `seam.rs` says how a `step.rs` is built: a reader, a decider, an actor.
- no batch forms: `declines.rs`, `held.rs`, `unowned/answered.rs`.
- a gate that never ran, or ran twice: `gate_lock.rs`, `disk_floor.rs`, `repeat.rs`; `flaky.rs` hook suites run again; `orphan.rs` an attempt
  whose runner died; `bring.rs` the lane's tree reset; `park.rs` a wind-down.
- a red: `red.rs` the order of what is tried, `eject.rs` a change ejected, `last_wrote.rs` which of several is blamed, `stream.rs` the gate read
  as it runs.
- a fix-up: `fixup.rs` the rules; under `fixup/`, `state.rs` where it stands, `stuck.rs` one nobody hands in, `unbriefed.rs` one never
  briefed, `across.rs` checks that stay passed over it, `fixed.rs` and `fold.rs` its reds, `head.rs` the lint
  the lane mends itself first, `late.rs` a review's reply after it.
- a refusal that names no change: `unowned.rs` and `unowned/`, `spec_taken.rs` (a spec fixed on `staging`), `gm_later.rs`, `again.rs` (the
  review ledger's row).
- what the run reads of a snapshot batch: `snapshot_base.rs`.
