# `rust/gate/crates/author/` - the authoring tools

Commands of `karo-gate`, one module a tool.
Paths are under `src/`.

| file | look here when |
|---|---|
| `claim.rs` | `claim` (`make claim SLUG=`): the next feature number, under a host-wide lock |
| `patch.rs` | `patch <file>`: anchored edits read from stdin, each its own write |
