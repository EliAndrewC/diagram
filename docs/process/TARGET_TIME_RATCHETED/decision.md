# TARGET_TIME_RATCHETED: a check target that gets slower fails

## The decision

Each timed target has a pinned baseline and a ceiling, and a run past its ceiling fails, so a slowdown is stopped and looked into rather than absorbed; the GM's numbers are hard ceilings and the baseline never rolls. The GM, 2026-08-30. The record of his words: `specs/171-runtime-ratchets/request.md`.

Feature 440 added: a quick run at or over the GM's 15 s ceiling is judged net of the host's load - divided by its slowdown, measured on quick's workers against a pinned time and never below 1 - and the output gives both times.

## Its guards

| rule | mechanism |
|---|---|
| a TARGET THAT GETS SLOWER FAILS (GM 2026-08-30, on `make done`'s median going 35 s -> 148 s in three days with nothing failing). `quick` fails at the GM's 15 s on the run itself; `done` at its ceiling on the median of green same-scope runs. The GM's numbers are HARD CEILINGS the mechanism sits under, and the baseline is PINNED, never rolling, because a rolling median follows a twenty-small-steps regression upward. A new target is a row; the AWS row is present and OFF | [`docs/settings/ratchets.json`](../../settings/ratchets.json); `tests/tooling/test_ratchets.py` (16 cases, including that the derivation REPRODUCES the GM's own two numbers - a two-point fit, which is the entire argument for trusting it elsewhere) |
| THE LANDING REFUSES AT ONCE WHAT ITS CLAIMS WAIT CANNOT CURE (feature 440, the GM 2026-10-27): `make land`'s preflight routes a claims refusal no wait can end - an owed claim with no check in flight, or an introduced finding - to its stops, before the gate runs; one a check in flight may answer still waits beside the gate. QUICK NET OF LOAD: quick's run at or over the GM's 15 s ceiling is divided by the host's slowdown (a calibration loop on quick's workers against its pinned 0.12 s, never below 1) before it is judged; the output gives both times. STALE TERMS: a line the same diff rewrote from one already about the subject is not named. | [`rust/gate/crates/land/src/land/claims_wait.rs`](../../../rust/gate/crates/land/src/land/claims_wait.rs) `claims_route`; [`docs/settings/ratchets.json`](../../settings/ratchets.json) `slowdown`; [`scripts/gates/l7r-gate.sh record stale-terms`](../../../scripts/gates/l7r-gate.sh) `rewritten_from`; `tests/tooling/test_land_claims_wait.py`, `test_ratchets.py`, `test_stale_terms.py` |
