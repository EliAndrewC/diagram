---
kind: adopted
title: the headless browser's waits
for: a page is rasterized or read as soon as it answers, with a ceiling no green run waits out
measured: 2026-11-17
measurement: READY_WAIT 60 s in every build (451 T70: the test build's 40 ms failed 1 of 40 runs under make closing-checks); CLOSE_WAIT 5 s, and 60 s in the test build (462 T575: a coverage profile's write outlasted 300 ms beside a busy disk); CROP_TIMEOUT 180 s, 30 s in tests (449 T108, T160: 150 ms was outlasted at a load of 18); BODY_WAIT 30 s (Playwright's default); KEPT_EVENTS 20,000 (2 in tests)
command: make audits (BACKFILL names any of these uncovered); grep -n 'const <NAME>:' in the files named in the prose
falsifier: a green run that waited out a ceiling (a run's seconds near the bound), or a red test that a longer wait turns green
threshold: one such run in thirty days (GUESS)
cost: a ceiling costs nothing on a page that answers; booked under tests and map generation (0.1 min) in make task-time SINCE=24h, 2026-12-01T01:52Z to 2026-12-02T01:52Z, 196 tasks landed (the make-target rows of every task section summed)
last-audited: never
cadence-days: 30
covers: BODY_WAIT
covers: CLOSE_WAIT
covers: KEPT_EVENTS
covers: READY_WAIT
covers: CROP_TIMEOUT
---

474 T04 (451 T260, 462 T260), the register's backfill, written 2026-12-02. Files: rust/browser/src/{serve,cdp,lit}.rs, rust/gate/crates/bundle/src/record/bundle/depiction.rs.
