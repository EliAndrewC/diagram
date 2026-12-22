# `rust/gate/crates/downloads/` - the download list and the access tags

What only the GM can fetch, and how open each cited source is.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `record/downloads.rs` | `record downloads <verb>`, the dispatch of the modules under `record/downloads/` |
| `record/downloads/parse.rs`, `parts.rs` | an entry's grammar; the list as the folder `research/to-download/`, its parts joined and cut |
| `record/downloads/add.rs` | a new entry and its number, taken under a host-wide lock |
| `record/downloads/ingest.rs` | the GM's marked copy taken in, and written out again (`sync`) |
| `record/downloads/check.rs` | what a push refuses in the list |
| `record/access_tags.rs` | `record access-tags`: what could be got of each source, and when |
