---
kind: adopted
title: a builder whose whole work is to mend failing tests runs on Sonnet, ahead of its trial
for: whether failing tests are mended as well, and for less, on Sonnet - the setting test-mends-model (session | sonnet), read at each start of a builder by rust/gate/crates/lane_dispatch/src/dispatch/model/mends.rs (S2860)
measured: 2026-12-29
measurement: docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-29/s2860-test-mends/results.md - 23 repairs mended in tests alone in a week, 7.3 M of price, the middle one 298 k, and 17 tasks, 7.1 M: 0.5% of the week
command: python3 docs/process/CHECK_AGENT_PINS_ITS_TIER/measurements/2026-12-29/s2860-test-mends/repairs.py
falsifier: a test made to pass by asking less of it, broken behavior mended as a test, or a finished one that costs no less, its second builder counted
threshold: any test found asking less that hid a fault
cost: what Sonnet mends wrongly before S2876 reads it, and a second builder where it gives a red back
last-audited: never
cadence-days: 30
covers: test-mends-model, test-mends-effort
---

The GM, 2026-12-29: "builder tasks which are specifically about fixing failing unit tests use Sonnet, presumably at low effort, because fixing
failing unit tests is a relatively straightforward task?" To end it at once: `make tiers SET=test-mends-model=session REASON="<why>"`.

- **Taken**: a repair whose red is in named tests alone, no change it ejected touching code of their crates; a task that promotion filed for a
  test that fails now and then, or whose title opens on the tests that fail.
- **Taken**: low effort, by the setting `test-mends-effort`. Low answered as medium did on the five past reds that both settled, and both failed the largest.
- **Taken**: settings of its own, so that it ends without ending the trial of `builder-model`.
- **Turned down**: a repair whose red is `builder-steps`: 3 of 13 were mended in paperwork alone, and its output does not tell which.
