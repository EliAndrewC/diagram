# `rust/gate/crates/task/` - the `task` crate

One of the six crates `task` was split into (497 T92), its rows moved out of `task`'s notes as they stood.
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise, `task_<x>/src/...` another of the six's.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `task` | the task gate's command line alone (497 T92): `lib.rs`'s `cli`, one arm a verb; what stood here is the five `task_*` crates | core, task_add, task_base, task_brief, task_tick, task_tree |
|  | `lane_door.rs` (499 T37): `verb`, the binary's task verb with what it asks of the lane (`before_next`, the lane's `task_add`, `after_verb`) named as the trait `LaneSteps`, so a task program can be built without the lane crates (499 T38); the binary answers it in process (`rust/gate/src/lane_steps.rs`) |  |
