# SPEC_VERDICT_READ_ONCE: a spec's review verdict has one reading

## The decision

The review gate and the merge's feature-complete check read a spec's verdict the same one way - a FAITHFUL line naming its review, or an arbiter's ruling on the spec as it reads now - because two readings drifted apart twice (features 387, 440). Feature 442. Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| ONE READING OF A SPEC'S VERDICT (feature 442): the review gate and the merge's feature-complete check both ask `hm_arbiter.spec_verdict` - a FAITHFUL line naming its review (no NOT, no mere mention), or an arbiter ruling (a round cap's or an asked one) on the spec as it reads now; two readings drifted twice (features 387, 440). SYNC-IN: no mirror lock at all when the mirror is already at GitHub main's tip (as after a landing's push); otherwise at most `SYNC_LOCK_WAIT`, the render in the background (a foreground render by hand is `render-sync`). A CRITERION LEFT BEHIND: the review round's leftovers search names a success criterion citing a requirement the change rewrote and left untouched itself (`STALE_TERMS_OK` as before). | [`scripts/hooks/lib/hm_arbiter.py`](../../../rust/guard/shared/check_rounds/src/checks/arbiter.rs) `spec_verdict`, `scripts/gates/review-gate.sh`, `l7r/diagram/rust/gate/crates/ci/src/ci/features.rs`; `scripts/sync-with-main.sh` `sync_in`; `scripts/gates/l7r-gate.sh record stale-terms` `criteria_left_behind`; `tests/tooling/ci/test_features.py`, `tests/hooks/test-sync-with-main.sh` (case_28), `tests/tooling/test_stale_terms.py` |
