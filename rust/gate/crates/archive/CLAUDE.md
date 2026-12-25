# `rust/gate/crates/archive/` - the source archive

`record archive <verb>`: every source the record cites, copied into the private repository. It drives the browser as a program, `l7r-browser serve`, never as a dependency.
Paths are under `src/`.

| file | look here when |
|---|---|
| `cli.rs` | the capture's commands: `url`, `backfill`, `report`, `gm-copies` (`make archive`, `make archive-sources`) |
| `cli/ops.rs`, `ops.rs`, `ops/` | housekeeping and lookups: `inbox`, `consulted`, `find`, `urls`, `relayout` (`make archive-inbox`, `make archive-find`) |
| `manifest.rs` | one URL archived, and its row under `research/archive/` |
| `capture.rs`, `fetch.rs`, `client.rs` | the order of live page, Wayback snapshot and the GM's copy; one fetch; the browser asked |
| `viewer.rs` | a page cited in a library's viewer (dl.ndl.go.jp, archive.org): its picture kept, a viewer alone refused as a copy |
| `backfill.rs` | many URLs at once, in lanes that never share a host |
| `store.rs` | the host's one working copy of the archive repository, its lock and its push |
| `testkit.rs` | the tests' world, which the `uncited` crate's tests use too |
