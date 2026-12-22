# `reviews` - which reviews are owed, and what they said

The command line `l7r-gate reviews <verb>` is `rust/gate/programs/reviews/src/reviews.rs`, and `make wait-reply` the
[`wait_reply`](../wait_reply/CLAUDE.md) crate.

How a module works, and why, is the comment at the top of its own file: this file says only which to open, and a new module gets one
line here.

| open (under `src/reviews/`) | when |
|---|---|
| `owed.rs`, `owed/` | a review is owed, or is not: a map or element new to the pool, redrawn code (`redrawn.rs`), a changed placement (`redrawn/placed.rs`), an occasion a feature declares (`declared.rs`), a discharge by the arbiter (`discharged.rs`) |
| `glyph.rs`, `checkpoint.rs` | the hourly glyph check; the feature's hourly checkpoint |
| `prereq.rs`, `prereq/` | may a review be dispatched now; `make review-verdict` (`verdict.rs`), `make review-fixed` (`scoped.rs`), a verdict that still stands (`stands.rs`) |
| `snapshot.rs` | what `make verify` copies for a reviewer, and the dispatch prompts |
| `tier_review.rs`, `tier_review/` | the batched review of the builders' `Decisions:` lists: its findings, carried or folded into a fix-up |
| `ledger.rs`, `ledger_passes.rs`, `ledger_passes/` | the review ledger: its lint and costs; `make ledger-owed`, a pass with no row, whose it is (`left.rs`, `left/`) and the commit that writes it (`own_commit.rs`) |
| `census.rs`, `calibration.rs` | `make review-census`; `make reviewer-calibration`, whether a reviewer is too harsh or too lenient (`docs/process/REVIEWER_CALIBRATION/`) |
| `coverage.rs`, `coverage/` | `make coverage-bundle` and `coverage-checked`, over the process reviewer notes |
| `gm_review.rs`, `gm_review/` | the GM-review queue: the one writer of `gm-review.jsonl` |
| `closing.rs`, `closing/landing.rs` | why a feature may not close; the state of an arbiter's tooling fix |
| `agent_sync.rs` | `make agent-sync`: the generated part of the pop-up checks' agent files |
| `clone_lock.rs` | the lock a commit made by a tool waits on |
| `readings.rs` | what these decisions ask of git and the gate, all in one place |
