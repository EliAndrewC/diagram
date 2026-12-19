# GM_REVIEW_AFTER_LANDING: what the GM is to review after a landing goes through one door

## The decision

A finding accepted with a reason, a known drift or a question for the GM is a row of the GM's review queue, written through one door, which gives the feature its one GM-review box; a push with an owed question is refused, and every other ruling and fix stays in the arbiter's record. Feature 375 (FR-012) and feature 432 (one door). Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| THE GM'S REVIEW AFTER LANDING (feature 375, FR-012; ONE DOOR, feature 432): a finding accepted with a reason (`make accept`), a known drift, or a QUESTION - a ruling's `for_gm` or a declined fix, written owed escalation-check and judged by `make gm-escalated` (KEEP: his decision, named in that turn's final message by `escalation_hooks.rs`; CUT: closed) - is a row of `gm-review.jsonl`, which brings the feature its one GM-review box (`[lands-open]`); every other ruling and fix stays in `arbiter.jsonl`, and a ruling's prose handing him a decision without `for_gm` is refused; a push with an owed question is refused (`l7r-gate push-checks`' gm-questions row); `make open-features` reads it `Done - GM review pending`; `make gm-review` lists his kept questions first, then owed ones, then rows to review; `make gm-reviewed` closes them, an overturned one becoming an open row of another feature | `rust/gate/crates/reviews/src/reviews/gm_review.rs` (`l7r-gate gm-review`, the queue's one writer, feature 449 T91), `rust/guard/shared/records/src/features.rs` (`l7r-gate open-features`, feature 449 T118); `rust/gate/crates/reviews/src/reviews/gm_review/tests.rs` |
