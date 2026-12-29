# `rust/gate/crates/lane/` - the lane's command line

`karo-gate lane <verb>`, the status line's segment, and the verbs that hold or end. The lane itself is in the crates below,
lowest first: `lane_base` (the log, the locks, a red's attribution), `lane_dispatch` (the agents it starts), `lane_watch` (what wakes the
session) and `lane_tier` (promotion: `staging` to `develop`), `lane_batch` and `lane_snapshot` (validation: `develop` to `main`),
`lane_runner` (the two processes). Above it stands its flow test alone (`lane_flow`). None names one above it. The log's states are read in the guard's `rust/guard/shared/lane`.

| crate | look here when | builds on |
|---|---|---|
| `lane` | a `make lane...` verb, the status line | `Cargo.toml` |
|  | `lane.rs`: every verb's dispatch, and what `make lane` prints; `lane/ticked_ejected.rs` its line of ticked tasks whose work is ejected |  |
|  | `lane/stop.rs`: `make lane-stop`, one runner or both |  |
|  | `lane/develop_fix.rs`: `make develop-fix`'s words read, and promotion's runner stopped and started around it |  |
|  | `quiet_job.rs`: `make quiet-job`, a script run apart whose good end wakes nobody; its record and end are `karo_lane::quiet_job` |  |
|  | `hold.rs`: `make lane-hold`, `make lane-release`, and the hold a landing by hand places |  |
|  | `end.rs`, `end/fixup_tree.rs`: `make lane-end`, and the fix-up's tree it frees |  |
|  | `detection.rs`, `validation.rs`: `make lane`'s lines of the open detection tasks and of validation switched off |  |
|  | `pool_run.rs`: the runner `make pool-run` or `make designate` starts; the run list itself is `lane_dispatch/src/dispatch/run.rs` |  |
|  | `segment.rs`: the status line's fields, plain values, each with its rule; every word is in the Jinja template `.settings/status-line.jinja`, read by `segment/format.rs` (`format/built_in.jinja` where no file ever read) |  |
|  | `segment/draft.rs`: `make status-line`, the line a draft of the template would give, each error named |  |
|  | `segment/active.rs`: the builders counted; `entered.rs` the `since` times; `stuck.rs` and `waits.rs` why promotion is held; `rebuild.rs` and `tree_hold.rs` a rebuild; `in_flight.rs` what a stop would lose |  |
|  | `segment/recent.rs`: how much of the lane's log the line reads, from its end |  |
|  | `segment/kept.rs`: the line kept in a file for the redraw, and why a redraw was blank (`karo-lane/segment-blank.log`) |  |
