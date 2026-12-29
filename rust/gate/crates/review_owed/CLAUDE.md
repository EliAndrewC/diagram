# `review_owed` - which reviews of maps and sheets are owed, and what they said

The map project's, by `.settings/split/`: the factory's hourly checkpoint is [`checkpoint`](../checkpoint/CLAUDE.md), which asks
`l7r-gate reviews owed --answered` by the command in `.settings/project/commands.toml`.

Built on [`reviews`](../reviews/CLAUDE.md), whose readers `reviews.rs` takes in by a glob, so `super::reply` may be that crate's. A name
only this crate reads stays here, where an edit rebuilds the fewest crates.

| open (under `src/reviews/`) | when |
|---|---|
| `owed.rs`, `owed/` | a review is owed, or is not: a map or element new to the pool, redrawn code (`redrawn.rs`), a changed placement (`redrawn/placed.rs`), an occasion a feature declares (`declared.rs`), a discharge by the arbiter (`discharged.rs`) |
| `glyph.rs` | the hourly glyph check |
| `prereq.rs`, `prereq/` | may a review be dispatched now; `make review-verdict` (`verdict.rs`), `make review-fixed` (`scoped.rs`), a verdict that still stands (`stands.rs`) |
| `snapshot.rs` | what `make verify` copies for a reviewer, and the dispatch prompts |
| `readings.rs` | what these decisions ask of git and the gate, all in one place |
