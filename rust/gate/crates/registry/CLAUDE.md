# `rust/gate/crates/registry/` - the map's kinds and their pop-ups

The kinds are the table in `kinds.rs`; each one's prose is a Markdown file under `l7r/diagram/interactive/assets/modals/`.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `kinds.rs` | a kind added, renamed or given another key |
| `about.rs` | how a pop-up's file is read, and what it is refused for |
| `items.rs` | a Guesses bullet `{NNNN#id}` filled from its research page |
| `conditions.rs`, `choices.rs` | text that depends on a settlement's knobs; the title card's choices |
| `headings.rs` | `check entry-headings`: a pop-up's `Entry:` still leads somewhere |
| `open_questions.rs` | `make open-questions` |
| `cli.rs` | `registry dump` and `registry silent` |
| `testkit.rs` | every kind's file in a scratch tree, for other crates' tests |
