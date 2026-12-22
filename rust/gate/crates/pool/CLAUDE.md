# `rust/gate/crates/pool/` - the map pool, its index and its cache

The walk every reader of the pool asks, and maps drawn or served. It names no other gate crate, because the engine for building and compound maps builds on it too; keep it so. Its own program, `l7r-pool`, does the work budget's counting run.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `walk.rs` | which folders are maps and of what kind: hamlet, generated compound, hand sheet, frozen exhibit |
| `index.rs` | `pool/index.html` |
| `map.rs`, `maps.rs` | `make map` (one map); `make maps` (the pool, choosing its own scope) |
| `cache.rs`, `cache/` | why a map was redrawn or served: `draw.rs` its key, `engine.rs` the engine's identity, `table.rs` and `hold.rs` the files read |
| `lib.rs` | `l7r-gate pool index`, `find`, `list`, `map`; `Currency`, whether many maps are current, in one walk |
| `counts.rs` | the counted work, compiled in only for the counting run |
