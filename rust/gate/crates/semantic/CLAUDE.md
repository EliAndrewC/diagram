# `rust/gate/crates/semantic/` - the research search

`make semantic-index`, `make semantic-find` and `make research-search`. The embedder is run as a program, `l7r-embed serve`, never a dependency.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `cli.rs` | the command lines |
| `corpus.rs`, `text.rs` | what is indexed; how a page is read and cut into passages |
| `index.rs`, `npz.rs`, `embed.rs` | the index built and committed in the archive; its files; the embedder asked, and how many searches may hold the model at once |
| `rank.rs` | similarity, and the order of ties |
| `search.rs`, `search/measure.rs` | meaning and text searched together; its measures |
