# `review_owed` - which reviews are owed, and what they said

Built on [`reviews`](../reviews/CLAUDE.md), whose readers `reviews.rs` takes in by a glob, so `super::reply` may be that crate's. A name
only this crate reads stays here, where an edit rebuilds the fewest crates.

| open (under `src/reviews/`) | when |
|---|---|
| `owed.rs`, `owed/` | a review is owed, or is not: a map or element new to the pool, redrawn code (`redrawn.rs`), a changed placement (`redrawn/placed.rs`), an occasion a feature declares (`declared.rs`), a discharge by the arbiter (`discharged.rs`) |
| `glyph.rs`, `checkpoint.rs` | the hourly glyph check; the feature's hourly checkpoint |
| `prereq.rs`, `prereq/` | may a review be dispatched now; `make review-verdict` (`verdict.rs`), `make review-fixed` (`scoped.rs`), a verdict that still stands (`stands.rs`) |
| `snapshot.rs` | what `make verify` copies for a reviewer, and the dispatch prompts |
| `coverage.rs`, `coverage/` | `make coverage-bundle` and `coverage-checked`, over the process reviewer notes |
| `note_marks.rs`, `note_marks/` | `make note-mark` and `note-marks`: where each of those notes stands, in a store that is not checked in |
| `readings.rs` | what these decisions ask of git and the gate, all in one place |
