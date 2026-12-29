# `rust/gate/crates/tree/` - the gate's view of a tree

What changed, what is already green, and who holds the gate.
Paths are under `src/`.

| file | look here when |
|---|---|
| `stamp.rs` | `karo-gate stamp`: an area's green stamp and the files its key covers |
| `delta.rs` | what this tree changed since main, and whether any of it is engine code (`is_engine`) |
| `state.rs` | the last verification, `verification-state.json` of the tree's git directory |
| `checks.rs` | which check a change starts |
| `lock.rs` | one `make done` at a time (`lock`, `own-make`) |
| `measure/ratchet.rs` | a target refused for getting slower, `rust/gate/crates/tree/ratchets.json` |
