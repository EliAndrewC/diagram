# `rust/gate/crates/rustc_base/` - the `rustc_base` crate

What the lane reads of `rustc`, moved below both (501 T98) so an edit of the checks rebuilds no crate of the lane.
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `rustc_base` | what a crate's manifest and sources say, and the critical slot's mark: what both the checks (`rustc`) and the lane read, and what that calls - a reader the checks alone use stays in `rustc` | core |
|  | `lib.rs`'s `BUILD_CRITICAL` (477 T676): the mark on a run whose builds are on the critical path, which `rustc/src/rustc/slot/critical.rs` reads as `MARK` and `lane_base/src/ask.rs` and `lane_tier/src/snapshot.rs` set |  |
|  | `lib.rs`'s `declared` (494 T52): whether a crate declares it reads one of some paths, asked of a hand-in's documents by `lane_tier/src/snapshot/waits.rs` |  |
|  | `lib.rs`'s `unit_tests_only` (449 T111): whether a crate's `cargo test` is its unit tests alone, so a green coverage run answers for it - asked by the checks and `lane_snapshot/src/run/snapshot/recheck.rs` (465 T23) |  |
|  | `blank.rs`'s `blanked`: a source's strings, characters and comments blanked, for a scan by lines (`rustc`'s `kept/readers.rs`, `fn_length.rs`) |  |
