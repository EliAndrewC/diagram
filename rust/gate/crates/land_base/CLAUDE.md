# `rust/gate/crates/land_base/` - the `land_base` crate

One of the six crates `land` was split into (497 T92), its rows moved out of `land`'s notes as they stood.
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise, `land_<x>/src/...` another of the six's.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `land_base` | what every crate of the landing reads (497 T92): git in a tree and what stands unfinished there, the two branches and their backup, a filing's ids; its tests' fixture `testkit.rs` | ci, core, plan |
|  | `unfinished.rs`, 451 T292: a cherry-pick, merge, revert or rebase in progress, an unmerged path or a staged change refused before the first pass, each with the command that finishes it - `land --unfinished <tree>` asks it for `scripts/sync-with-main.sh`'s push and `scripts/land-tooling.sh`; |  |
|  | `tools_look.rs` (501 T73, 464 T71): the shared tools' build of `staging`'s new tip started by the swap that moves it (`branches.rs`'s `advance`), `develop`'s by the correctness tier; from the gate's own programs alone, or a test's stand-in script |  |
|  | `scratch_tree.rs` (494 T70): a scratch tree removed, its build directory with it |  |
|  | `lay.rs` (468 T139): one writer's change laid onto another's text - `git merge-file`, else its inserted lines put beside their line - which the lane's carry (`review/own.rs`) and `land_filing/src/file_staged/carried.rs` (the session's uncommitted edits carried onto the tip a filing moved the clone to) share |  |
|  | `lay.rs`'s `fresh` (468 T267): a run's lines the other text already holds - a task's line (box or plan heading, `T<n>`) new to the base found once there, with the run's lines beside it there in order - not inserted again, so a carry whose first box the session committed first files no second copy (lane-217's 470 T138, lane-225's 470 T168) |  |
|  | `lay.rs`'s `fresh` (468 T271): the lines taken back before a task's line are blank lines alone, so a carry whose SECOND box the session committed first keeps its first box whole (lane-226's f295: T168 laid without its `research` line) |  |
