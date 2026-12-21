# SYNC_IN_LOCK_BOUNDED: the sync with main waits a bounded time for the mirror's lock

## The decision

The sync with main takes no mirror lock when the mirror already stands at GitHub main's tip, and otherwise waits at most `SYNC_LOCK_WAIT` for it, rendering in the background, so an edit is not held behind a push or a render. Feature 442. Labeled a convention: the row quotes no ruling of the GM's.

A prompt runs no sync at all (494 T93; the GM 2026-12-19: "can't we just completely get rid of the sync that happens on user prompts now"). `origin/main` is moved by the push that lands, which also refreshes the mirror and starts its render.

The edit hook's sync is not held behind GitHub either (494 T45). In the coordinator's tree under the staged tiers, which takes `develop` alone, it asks GitHub nothing. In a tree that takes main it asks once, for at most `SYNC_FETCH_SECS` (10 s, a guess), and goes on with the `origin/main` it has, saying so in one line. A sync run by hand waits in full.

## Its guards

| rule | mechanism |
|---|---|
| ONE READING OF A SPEC'S VERDICT (feature 442): the review gate and the merge's feature-complete check both ask `hm_arbiter.spec_verdict` - a FAITHFUL line naming its review (no NOT, no mere mention), or an arbiter ruling (a round cap's or an asked one) on the spec as it reads now; two readings drifted twice (features 387, 440). SYNC-IN: no mirror lock at all when the mirror is already at GitHub main's tip (as after a landing's push); otherwise at most `SYNC_LOCK_WAIT`, the render in the background (a foreground render by hand is `render-sync`). A CRITERION LEFT BEHIND: the review round's leftovers search names a success criterion citing a requirement the change rewrote and left untouched itself (`STALE_TERMS_OK` as before). | [`scripts/hooks/lib/hm_arbiter.py`](../../../rust/guard/shared/check_rounds/src/checks/arbiter.rs) `spec_verdict`, `scripts/gates/review-gate.sh`, `l7r/diagram/rust/gate/crates/ci/src/ci/features.rs`; `scripts/sync-with-main.sh` `sync_in`; `scripts/gates/l7r-gate.sh record stale-terms` `criteria_left_behind`; `tests/tooling/ci/test_features.py`, `tests/hooks/test-sync-with-main.sh` (case_28), `tests/tooling/test_stale_terms.py` |
