# `reviews` - the tier review, the GM-review queue, and what the reviews' crates share

What a delta owes is the project's own program (`.settings/project/reviews.toml`) and the ledger [`review_ledger`](../review_ledger/CLAUDE.md), both
built on this one, so a name both read goes here (`reviews.rs`). The command line `karo-gate reviews <verb>` is
`rust/gate/programs/reviews/src/reviews.rs`, and `make wait-reply` the [`wait_reply`](../wait_reply/CLAUDE.md) crate.

| open (under `src/reviews/`) | when |
|---|---|
| `tier_review.rs`, `tier_review/` | the batched review of the builders' `Decisions:` lists: its findings, carried or folded into a fix-up |
| `gm_review.rs`, `gm_review/` | the GM-review queue: the one writer of `gm-review.jsonl` |
| `closing.rs`, `closing/landing.rs` | why a feature may not close; the state of an arbiter's tooling fix |
| `closing/follow_ups.rs` | what a closing feature leaves to check later, held by a standalone task: the reader and the writer |
| `clone_lock.rs` | the lock a commit made by a tool waits on |
| `clone_kept.rs` | the refs that keep a commit until `staging` holds it: a tool's, and one a checkout left |
