# `rust/gate/crates/research/` - the research record, read, built and checked

The library under every record tool; each module of `record/` is named for its subject.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `record/questions.rs`, `store.rs`, `contents.rs`, `fragments.rs` | where a question, its notes and a registry entry stand on disk; the table of contents |
| `record/notes.rs`, `originals.rs`, `passages.rs`, `absence.rs`, `items.rs`, `money.rs` | one kind of markup on a page |
| `record/site.rs`, `site/`, `site_links.rs`, `site_pages.rs`, `site_notes.rs` | `make record`: the site built and written |
| `record/rules.rs` | a page the build refuses |
| `record/source_tags.rs`, `blocked.rs`, `archive.rs`; `sources.rs`, `citations.rs` | the registry's works: tags, banned sources, what is archived, what cites what |
| `glossary.rs`, `glossary/source.rs` | the glossary, one file a word |
| `tools.rs`, `tools/` | the commands: `site`, `check`, `glossary`, `footnote-census`; `memo.rs` keeps a pass by its inputs |
| `verbatim.rs`, `verbatim/` | `quote-verbatim`; `canon.rs` a citation of the GM's notes, read from `/host-l7r-repo` |
| `prepass.rs`, `style.rs`, `source_pages.rs`, `pages.rs` | the other prepasses; the saved-page cache |
| `pyre.rs` | Python's word and space classes and `casefold`, which the ported patterns rest on |
