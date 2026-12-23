# `rust/gate/crates/lane/` - the lane's command line

`l7r-gate lane <verb>`, the status line's segment, the verbs that hold or end, and the flow test. The lane itself is in the crates below,
lowest first: `lane_base` (the log, the locks, a red's attribution), `lane_dispatch` (the agents it starts), `lane_watch` (what wakes the
session) and `lane_tier` (promotion: `staging` to `develop`), `lane_batch` and `lane_snapshot` (validation: `develop` to `main`),
`lane_runner` (the two processes). None names one above it. The log's states are read in the guard's `rust/guard/shared/lane`.

What each crate builds on is in `rust/gate/CLAUDE.md`. How a module works, and why, is its head comment: a new module gets one row here, of one
line, and its account goes there.

| crate | look here when | builds on |
|---|---|---|
| `lane` | a `make lane...` verb, the status line, the flow test | `Cargo.toml` |
|  | `lane.rs`: every verb's dispatch, and what `make lane` prints; `lane/ticked_ejected.rs` its line of ticked tasks whose work is ejected |  |
|  | `lane/stop.rs`: `make lane-stop`, one runner or both |  |
|  | `hold.rs`: `make lane-hold`, `make lane-release`, and the hold a landing by hand places |  |
|  | `end.rs`, `end/fixup_tree.rs`: `make lane-end`, and the fix-up's tree it frees |  |
|  | `detection.rs`, `validation.rs`: `make lane`'s lines of the open detection tasks and of validation switched off |  |
|  | `pool_run.rs`: the runner `make pool-run` starts; the run list itself is `lane_dispatch/src/dispatch/run.rs` |  |
|  | `segment.rs`: the status line's fields, plain values, each with its rule; every word is in the Jinja template `docs/settings/status-line.jinja`, read by `segment/format.rs` (`format/built_in.jinja` where no file ever read) |  |
|  | `segment/draft.rs`: `make status-line`, the line a draft of the template would give, each error named |  |
|  | `segment/active.rs`: the builders counted; `entered.rs` the `since` times; `stuck.rs` and `waits.rs` why promotion is held; `rebuild.rs` and `tree_hold.rs` a rebuild; `in_flight.rs` what a stop would lose |  |
|  | `segment/kept.rs`: the line kept in a file for the redraw, and why a redraw was blank (`l7r-lane/segment-blank.log`) |  |
|  | `flow/tests/`: THE FLOW TEST, the real hand-in, promotion, landing, ejection and tick on a scratch repository, a file a case named for its step; a change to one of those steps extends it (`scripts/container/builder/common.md`) |  |
|  | `flow/tests/rows_again.rs`: a batch with two refused changes, the second hidden by the first, loses both in one attempt |  |
