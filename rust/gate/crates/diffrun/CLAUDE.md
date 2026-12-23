# `rust/gate/crates/diffrun/` - the differential runner

`l7r-gate diff-run` (`make diff-run`): an old and a new side of a tool compared case by case. Usage and the cases file's format: `docs/process/diff-run.md`.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `lib.rs` | the command line, `--all`'s reason and its line in the guard log |
| `cases.rs` | the cases file read and refused |
| `keys.rs`, `runner.rs` | which side of a case runs again, what is kept, the workers, the report |
| `run.rs`, `checkout.rs`, `reuse.rs` | one side run in its world; the sparse checkout; a world reset and used again (`--fresh-worlds` turns that off) |
| `norm.rs` | the normalizations and the comparison |
