# `rust/gate/crates/archive/` - the `archive` crate

This crate's rows of the gate's module table, split out of `rust/gate/CLAUDE.md` (477 T110) so a session working in one
crate loads its own entries alone. The index - every crate, what each builds on, how the binary and its checks are put
together - stays `rust/gate/CLAUDE.md`; a path a row names bare is under this crate's `src/` unless it says otherwise.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `archive` | `record archive url|backfill|report|gm-copies` (`cli.rs`; `make archive`, `make archive-sources`, and `make reserve ... URL=`'s archiving at citation, which `record`'s `reserve` asks in process), `scripts/record/archive.py`'s port (T146, phase 4's S3a, `ask:449-phase4-slices`): one fetch `fetch.rs`, one capture `capture.rs`, the archive's working copy `store.rs` (its one writer), the manifest's rows and one URL archived `manifest.rs`, the lanes `backfill.rs`; the browser is `l7r-browser serve` run as a program (`client.rs`, through `scripts/gates/l7r-gate.sh browser`), never a dependency; | core, research, downloads |
|  | `archive_ops.py`'s port (T147, S3b): `record archive inbox|consulted|find|urls|relayout` (`ops.rs`, `ops/find.rs`, `ops/relayout.rs`, their command line `cli/ops.rs`; `make archive-inbox`, `make archive-sources CONSULTED=1`, `make archive-find`; `urls` asked in process by `make source-outcome`, the inbox by `record downloads ingest` through `cli::inbox_cli`); no door left (the eight retired with S3b, `push` with S4, T138, when `semantic_index.py` went); |  |
|  | `testkit` (a feature) its tests' world, which the `uncited` crate's tests use |  |
