# CLAIMS_REFUSAL_ROUTED_EARLY: the landing stops at once on a claims refusal no wait can cure

## The decision

Before its gate runs, the landing's preflight sends a claims refusal that no waiting can end - an owed claim with no check in flight, or a finding the delta introduced - to its stops, so the gate is not paid for a landing that cannot finish; a refusal a check in flight may still answer waits beside the gate.

## Its guards

| rule | mechanism |
|---|---|
| THE LANDING REFUSES AT ONCE WHAT ITS CLAIMS WAIT CANNOT CURE (feature 440, the GM 2026-10-27): `make land`'s preflight routes a claims refusal no wait can end - an owed claim with no check in flight, or an introduced finding - to its stops, before the gate runs; one a check in flight may answer still waits beside the gate. QUICK NET OF LOAD: quick's run at or over the GM's 15 s ceiling is divided by the host's slowdown (a calibration loop on quick's workers against its pinned 0.12 s, never below 1) before it is judged; the output gives both times. STALE TERMS: a line the same diff rewrote from one already about the subject is not named. | [`rust/gate/crates/land/src/land/claims_wait.rs`](../../../rust/gate/crates/land/src/land/claims_wait.rs) `claims_route`; [`docs/settings/ratchets.json`](../../settings/ratchets.json) `slowdown`; [`scripts/gates/l7r-gate.sh record stale-terms`](../../../scripts/gates/l7r-gate.sh) `rewritten_from`; `tests/tooling/test_land_claims_wait.py`, `test_ratchets.py`, `test_stale_terms.py` |
