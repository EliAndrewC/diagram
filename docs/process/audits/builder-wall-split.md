---
kind: adopted
title: the next lever on a builder's time is the wait for a compiler place, then the compile, not the model's turns
for: a speed task for builders is picked by its share of a builder's own clock, measured (494 T36, the GM's question of 2026-12-17)
measured: 2026-12-25
measurement: F494/measurements/2026-12-25/494-t36-builder-split/results.md - 113 fix builders of a day in trees that compile: 32% waiting for a compiler place, 27% compiling, 15% the checks' other parts, 8% model turns; median wall 39.7 minutes, against 25.6 on 2026-12-16
command: python3 F494/measurements/2026-12-25/494-t36-builder-split/split.py, its WINDOWS and days set to the days asked
falsifier: the same split on a later day with the wait and the compile together under a third of a fix builder's clock
threshold: a third (GUESS: their share on 2026-12-16 was 34%)
cost: none at run time; the script reads the transcripts and event logs for some minutes
last-audited: 2026-12-25
cadence-days: 30
---

The faster compiles of 2026-12-17 (the token pool, opt-level 0, the pre-warm) did not make builders faster: a fix builder's median wall
was 25.6 minutes the day before and 40.5 the day after. What followed: S148, on the few long builds that hold half of the compile minutes;
and 502 T35, already open, on the process-ident check. Weighed and not taken: more compiler places, since the one look at the cores found
21.3 of 22 busy.

S148 read those long builds on 2026-12-26 (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-26/standalone-s148-long-builds/results.md`):
an edit under some 50 crates and crates built from nothing share them about evenly, and the guard's crates, optimized in test builds, are
30% of their compiler time. S1594 and S1906 took the optimizing out, and S1917
read the 36 hours after: 4 to 6%, and the crates stay unoptimized.
