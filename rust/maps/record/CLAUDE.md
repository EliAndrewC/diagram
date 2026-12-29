# `rust/maps/record/` - the research record's own files

A library, which `rust/maps/guards` and the research crates under `rust/gate/crates/` are built on, so that a file has one reader and one writer. No crate
of the factory's is. Paths are under `src/`.

| file | look here when |
|---|---|
| `blocked.rs` | the list of blocked domains, which URL falls under it, and the refusal |
| `consulted.rs` | the ledger of sources consulted: a URL normalized, where the ledger is, its lock, its lines |
| `attempts.rs`, `attempts/` | the log of what each source was tried for and what came of it |
| `backfill_parts.rs` | feature 413's money `backfill.md`: rolled over at the md-size bar (`write`), read whole with its parts (`full`) |
