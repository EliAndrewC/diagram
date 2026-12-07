# TARGET_TIME_RATCHETED: a check target that gets slower fails

## The decision

Each timed target has a pinned baseline and a ceiling, and a run past its ceiling fails, so a slowdown is stopped and looked into rather than absorbed; the GM's numbers are hard ceilings and the baseline never rolls. The GM, 2026-08-30. The record of his words: `specs/171-runtime-ratchets/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| a TARGET THAT GETS SLOWER FAILS (GM 2026-08-30, on `make done`'s median going 35 s -> 148 s in three days with nothing failing). `quick` fails at the GM's 15 s on the run itself; `done` at its ceiling on the median of green same-scope runs. The GM's numbers are HARD CEILINGS the mechanism sits under, and the baseline is PINNED, never rolling, because a rolling median follows a twenty-small-steps regression upward. A new target is a row; the AWS row is present and OFF | [`dev/ratchets.json`](../../../dev/ratchets.json); `tests/tooling/test_ratchets.py` (16 cases, including that the derivation REPRODUCES the GM's own two numbers - a two-point fit, which is the entire argument for trusting it elsewhere) |
