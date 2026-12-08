# `rust/gate/crates/diffrun/` - the `diffrun` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `diffrun` | `l7r-gate diff-run` (`make diff-run`, T161): the shared differential runner every port's comparison uses - the cases file `cases.rs`, the two keys `keys.rs`, a side run in a fresh world `run.rs`, the world's sparse checkout `checkout.rs` (T169), a worker's whole world kept for the run and reset between cases `reuse.rs` (T179; `--fresh-worlds` the run without it), the normalizations and the comparison `norm.rs`, the kept results, the report and the owed sides' workers (`--jobs`, T173) `runner.rs`; | core |
|  | `--all`'s reason refused short and recorded in the guard log here, not in the Makefile; usage and format `docs/guidance/process/diff-run.md` |  |
