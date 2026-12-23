# `rust/gate/crates/author/` - the authoring tools

Commands of `l7r-gate`, one module a tool.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `claim.rs` | `claim` (`make claim SLUG=`): the next feature number, under a host-wide lock |
| `trial.rs` | `trial-start` and `trial-review` (`make trial`, `make trial-review`) |
| `patch.rs` | `patch <file>`: anchored edits read from stdin, each its own write |
