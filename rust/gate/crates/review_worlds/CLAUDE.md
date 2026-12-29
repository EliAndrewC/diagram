# `review_worlds` - the scratch worlds the reviews' tests stand in

A dev-dependency of `reviews`, `checkpoint`, `review_ledger` and the project's own reviews, whose tests name it `tests` (`super::tests::dir`). It names none of them.

| open (under `src/`) | when |
|---|---|
| `lib.rs` | a test needs a repository held in memory (`repo`), a real one (`real_repo`), files alone (`bare`), a map, a sheet, a feature or an event log |
| `layout.rs` | the branch layout of a test world: the coordinator's tree in its registry |
