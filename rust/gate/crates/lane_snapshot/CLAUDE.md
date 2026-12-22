# `rust/gate/crates/lane_snapshot/` - the batch step and the snapshot batch

Validation's own half: a batch formed or resumed, and a batch cut from `develop`, over the run `../lane_batch/CLAUDE.md` holds. `run.rs` takes that
crate's `run` in by a glob, so `crate::run::<x>` may be a module of either.

What each crate builds on is in `rust/gate/CLAUDE.md`. How a module works, and why, is its head comment: a new module gets one row here, of one
line, and its account goes there. A row on `run/snapshot/` goes in the part below.

| part | its rows |
|---|---|
| this file | every other row |
| [`guide/01-run-snapshot-rows.md`](guide/01-run-snapshot-rows.md) | the changes made to the snapshot batch's modules (`run/snapshot.rs`, `run/snapshot/`), a task a row |

| crate | look here when | builds on |
|---|---|---|
| `lane_snapshot` | how a batch is formed or resumed; the snapshot batch; the run's end-to-end tests (`run/tests/`) | `Cargo.toml` |
|  | `run.rs`: the step and the resume; `run/form.rs` a batch formed; `run/fixup_poll.rs` one that awaits its fix-up |  |

The modules of `run/snapshot/`, each `step.rs` the decisions of the file it sits under:

- `develop` ahead of `main` with no hand-in: `filings.rs` (filings alone), `alone.rs` (engine code or a repair).
- the batch does not start: `stalled.rs` (main being taken), `pending.rs` and `claims_owed.rs` (a change held before the gate).
- a change left out: `out.rs`, `out/rests.rs`; one ejected by `make lane-eject`: `asked.rs`.
- a red: `red.rs` what is owed, `red/bisect.rs` the search (`bisect/chains.rs` a change kept with its repairs, `bisect/gate.rs` a part run),
  `red/candidate.rs` the batch made again, `recheck.rs` a red `staging` has mended.
- the tier review: `review.rs`; `spent.rs` a finding on a fix-up already spent.
