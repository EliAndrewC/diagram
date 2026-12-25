# `review_ledger` - the review ledger, and what it says of each check and reviewer

Built on [`reviews`](../reviews/CLAUDE.md), whose readers `reviews.rs` takes in by a glob, so `super::reply` may be that crate's.

| open (under `src/reviews/`) | when |
|---|---|
| `ledger.rs`, `ledger_passes.rs`, `ledger_passes/` | the review ledger: its lint and costs; `make ledger-owed`, a pass with no row, whose it is (`left.rs`, `left/`; what its transcript says of that, kept: `facts.rs`) and the commit that writes it (`own_commit.rs`) |
| `census.rs`, `calibration.rs` | `make review-census`; `make reviewer-calibration`, whether a reviewer is too harsh or too lenient (`docs/process/REVIEWER_CALIBRATION/`) |
| `agent_sync.rs` | `make agent-sync`: the generated part of the pop-up checks' agent files |
