# `rust/gate/crates/land/` - the `land` crate

One of the six crates `land` was split into (497 T92), its rows moved out of `land`'s notes as they stood.
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise, `land_<x>/src/...` another of the six's.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `land` | the landing's command line alone (497 T92): `lib.rs`'s `cli`, its verbs (`verbs.rs`) and the lane flow test's doors (`doors.rs`); what stood here is the five `land_*` crates | core, land_base, land_carry, land_filing, land_hand_in, land_run, task_base |
|  | `verbs.rs` (477 T89, split out of `land_run/src/lib.rs` at the 1,000-line bar): `cli_held`'s verbs that are not a landing - `--unfinished`, `--carry`, `--hand-in`, the merge drivers, `--pull-stubs`, `--merge-archive`, `--tiers-init`, the filings onto `staging`, `--take-main`, `--keep` - each dispatched to its module, none recorded as a landing |  |
|  | `doors.rs` (486 T01, T02; out of `land_run/src/lib.rs` at the 1,000-line bar): `hand_in_with` and `land_with`, the hand-in and the landing as `make builder-done` and the lane's `make land` run them, their variables (and the landing's tools) the caller's - the doors the lane crate's flow test runs them through |  |
|  | `lane_door.rs` (499 T37): `land_or_hand_in`, `l7r-gate land` and `tick` with what they ask of the lane (the landing `held` under the lane's hold, `serves_hand_ins`, the two runner starts) named as the trait `LaneSteps`, so a land program can be built without the lane crates (499 T38); the binary answers it in process (`rust/gate/src/lane_steps.rs`) |  |
