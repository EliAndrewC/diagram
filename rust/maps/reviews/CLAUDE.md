# `rust/maps/reviews` - which reviews of maps and sheets are owed, and what they said

The map project's program `karo-maps-reviews`. `karo-gate reviews <verb>` starts it for the verbs that `.settings/project/reviews.toml` lists,
and is not built on it: [`../../gate/programs/reviews/src/reviews.rs`](../../gate/programs/reviews/src/reviews.rs). Develop's refresh builds it and keeps it.
The factory's hourly checkpoint is [`checkpoint`](../../gate/crates/checkpoint/CLAUDE.md).

Built on [`reviews`](../../gate/crates/reviews/CLAUDE.md), whose readers `reviews.rs` takes in by a glob, so `super::reply` may be that crate's.

| open (under `src/reviews/`) | when |
|---|---|
| `owed.rs`, `owed/` | a review is owed, or is not: a map or element new to the pool, redrawn code (`redrawn.rs`), a changed placement (`redrawn/placed.rs`), an occasion a feature declares (`declared.rs`), a discharge by the arbiter (`discharged.rs`) |
| `glyph.rs` | the hourly glyph check |
| `prereq.rs`, `prereq/` | may a review be dispatched now; `make review-verdict` (`verdict.rs`), `make review-fixed` (`scoped.rs`), a verdict that still stands (`stands.rs`) |
| `snapshot.rs` | what `make verify` copies for a reviewer, and the dispatch prompts |
| `tests.rs` | a test needs a map, a sheet or a drawing in its world |
| [`../agent_sync/src/lib.rs`](../agent_sync/src/lib.rs) | `make agent-sync`: the generated part of the agent files that repeat a page |
| `readings.rs` | what these decisions ask of git and the gate, all in one place |
