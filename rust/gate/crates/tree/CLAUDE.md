# `rust/gate/crates/tree/` - the gate's view of a tree

What changed, what is already green, and who holds the gate.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `stamp.rs` | `l7r-gate stamp`: an area's green stamp and the files its key covers |
| `delta.rs` | what this tree changed since main, and whether any of it is engine code (`is_engine`) |
| `state.rs` | the last verification, `verification-state.json` of the tree's git directory |
| `checks.rs` | which check a change starts |
| `lock.rs` | one `make done` at a time (`lock`, `own-make`) |
| `exempt.rs` | `docs/settings/coverage-exempt.json` |
| `measure/ratchet.rs` | a target refused for getting slower, `docs/settings/ratchets.json` |
