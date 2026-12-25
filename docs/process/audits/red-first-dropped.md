---
kind: adopted
title: no run of the new tests before the code, but for a bug nobody has seen happen
for: 494 T94, builders write their tests with the code and run both together, no run of the new tests before the code; kept for a bug fix whose fault the builder has not seen happen
covers: rule: no red-first run outside an unseen bug (docs/process/TESTS_WRITTEN_WITH_CODE/measurements/2026-12-19/red-first/results.md, RN-215)
measured: 2026-12-19
measurement: builder tasks of 2026-12-19T01:35Z to 13:35Z (docs/process/TESTS_WRITTEN_WITH_CODE/measurements/2026-12-19/red-first/results.md) - of 33 that landed code and ran tests, 5 had a surprise and none changed its design; one test (489 T99) tested nothing and only the early run showed it; the early runs took 207 of 4,382 builder minutes, 40 to 136 of them saved without it (estimate)
command: read the RED-FIRST sections of /diagram/.git/l7r-reports/ and the builders' transcripts for the window, as the record says
falsifier: tests found to test nothing, or fixes that did not mend their fault, in tasks with no early run
threshold: 2 in 100 landed code tasks (GUESS: 1 of 33 was seen with the early run in place)
cost: make task-time, compile and slot wait
last-audited: never
cadence-days: 30
---
The GM's words: `specs/494-lane-builder-followups-5/request.md`, "2026-12-19: whether running the failing tests before the code
earns its compile". His test: if the early run only ever fails as expected, it is not worth its time, turns and tokens; if it often
warns of a problem with the design, it is. Three of the five surprises were faults of the test's own setup, which the first run after
the code shows too, and one was a test that passed early and stayed as a pin.

Weighed: keeping the rule whole (the one empty test caught, at 1 to 3% of builder time); dropping it whole (a fix for a fault never
seen would have no proof the fault is real); the middle taken here. No search was made for tests never seen red that later proved
empty, so the falsifier has no base rate yet. 100% line coverage is unchanged.
