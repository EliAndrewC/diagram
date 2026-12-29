What the pool holds is asked of the one pool walk, and nothing lists the pool for itself

- `walk_asked`: whatever needs the pool's maps asks `l7r_gate_pool::walk` (`rust/gate/crates/pool/src/walk.rs`), or `karo-gate pool
  find` and `pool list` from the shell. It never globs, lists or greps the folders.
- `trees_named`: the asker says which trees and which kinds of map it means.
- `new_kind_classified`: a new kind of map is a new kind in the walk. Until it is, the walk reports its folders as nothing a map
  is made of.

**Asked, not refused**, so there is no escape:

- `reader_questioned`: question 14 of `docs/process/map-work-checklist.md` asks how new code finds its maps.
