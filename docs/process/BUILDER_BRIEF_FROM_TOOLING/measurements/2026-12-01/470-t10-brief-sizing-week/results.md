# 470 T10: a week of briefs made by `make builder-brief`, read for the two sizing rules T334's replay left open

Measured 2026-12-01 by `collect.py` (every subagent transcript of the coordinating session whose first user message carries a
`BUILDER-BRIEF` marker line; a pointer to a brief file expanded where the file still holds that marker) and `analyze.py` (the
guard's `EDITS` rule as built, and two candidate numbered-list forms, over the dispatch prompt and over the full brief).

    python3 -I collect.py briefs.json && python3 -I analyze.py briefs.json

## The corpus

906 builder dispatches, 2026-11-26T22:29Z to 2026-12-02T00:54Z: fix 739 (JOBS 1/2/3: 538/149/52), build-half 58, closing-half 51,
measurement 31 (JOBS=1: 30, JOBS=2: 1), fixup 27. 840 carried the brief inline; the 66 from 2026-12-01T20:08Z on carry only the
marker and `Your full brief is at <file>`.

## Question 1: refuse a measurement of more than one job (a KIND for measure-then-build)?

- The one measurement of JOBS=2 (461 T259,T261, 2026-11-30T13:24Z) is a BUNDLE of two measurements, no build: the rule would refuse
  a correct brief. True positives: 0 of 31.
- A measurement and a build in one brief (451 T308's shape) came as `KIND=fix`, its Job 1 the measurement: 451 T355 ("Job 1, the
  measurement, written up before any code", 2026-11-27T01:32Z) and 451 T367,T411 ("Job 1 ... measure first, read-only",
  03:30Z) - 2 of 906, none in the 6 days after. A JOBS rule on `KIND=measurement` would have caught neither.

Decision: NO. `oversize` keeps a measurement of 2 or 3 jobs (a bundle); a test pins it.

## Question 2: join the numbered-list form `(n) ...` to the EDITS rule?

Over the 31 measurement briefs: `EDITS` (Job/Part/Step) fired 0 times. A numbered form with the same words (`(n)` or `n.`/`n)` at a
line's start, or `(n)` inline) would fire on 4 briefs, every one a measurement that ordered no edit (13% of measurements wrongly
refused): 451 T420 (`(1) Each wide slot-wait ... the build it waited for`), 451 T445 (`(3) If a cause remains, file it with ... the fix's shape`), 461 T126
(`6. The develop-to-main tier ... the fix-up builder (T120)`, a design question) and 462 T579 (`(1) WHERE LINT RUNS ... what a fresh fix-up builder would have to restructure`).
Over the 875 other briefs it would fire on 14 (line form) to 16 (inline), which it never refuses. True positives: 0.

Decision: NO. The numbered form stays out of `EDITS` (the guard's test already pins `(2) fix the reader` as a pass).

## Found: the EDITS rule cannot see a brief kept in a file

Since 2026-12-01T20:08Z every dispatch (66 of 66) carries its brief as a file pointer; the guard reads the prompt only, so `EDITS`
sees no job line. No measurement was dispatched in that window, and the rule caught 0 of 31 in the week before, so no outcome is
lost: recorded in the guard's NOT-caught list (constitution XIV: the claim restated), not built.
