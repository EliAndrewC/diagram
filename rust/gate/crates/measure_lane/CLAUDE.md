# `rust/gate/crates/measure_lane/` - what the lane, the builder pool and their builds did

Split from `measure`, which re-exports these modules and holds the command line. Each is one report under `measure/`; its head comment gives its method.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `census.rs` | the compiler processes running now (`make census`) |
| `holders.rs`, `holders/` | the memory each kind of build holds; `marks.rs` a build killed (`make holder-peaks`) |
| `cover_builds.rs` | coverage builds, their peak memory, the kills (`make cover-builds`) |
| `tool_builds.rs`, `tool_builds/` | why a builder's tree built a tool again (`make tool-builds`) |
| `slot_tell.rs`, `slot_tell/` | why a one-crate build was told to take a wide slot (`make slot-tell`) |
| `crate_split.rs`, `crate_split/` | what splitting a crate buys (`make crate-split-build`, `make crate-split-replay`) |
| `check_changes.rs`, `tier_counts.rs` | the correctness tier's minutes by kind of change; the tiers' counts (`make check-changes`, `make tier-counts`) |
| `fixup_builders.rs`, `fixup_prewarm.rs`, `fixup_reruns.rs` | a lane fix-up: its builder's minutes, its pre-warm, the partial run after it |
| `pool_count.rs`, `tree_idle.rs` | trees held against the builder count; a tree's idle minutes (`make pool-count`, `make tree-idle`) |
