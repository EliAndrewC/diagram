# `rustc_base` - what the lane reads of the Rust checks

A crate's manifest and sources read, and the mark of a build on the critical path. The lane's crates build on this and not on `rustc`, so an
edit of the checks rebuilds none of them; a reader the checks alone use stays in `rustc`. Under `src/`:

| file | look here when |
|---|---|
| `lib.rs`, `BUILD_CRITICAL` | which runs' builds go first: the lane sets it, `rustc`'s `slot/critical.rs` reads it |
| `lib.rs`, `declared` | whether a crate declares that it reads one of some paths |
| `lib.rs`, `unit_tests_only` | whether a crate's `cargo test` is its unit tests alone, so that a green coverage run answers for it |
| `why.rs` | which crates a compile compiled and why each, by cargo's log: the `units` of a compile's and of a tool build's line |
| `blank.rs` | a source with its strings, characters and comments blanked, for a scan by lines |
