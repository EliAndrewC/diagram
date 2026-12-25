---
kind: declined
title: building here (not built; left for more data, the levers filed) a catch before the hand-in of the lint and coverage reds that turn a lane batch red at its first attempt
for: 477 T672, why nearly every lane batch was red at attempt 1 in lint or coverage (the GM 2026-12-16/17); measured before any lever is built
measured: 2026-12-16
measurement: docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/477-t672-first-attempt-reds/results.md - 2026-12-14 to 2026-12-17, 87 first attempts, 35 red at make static (lint 30, cover 28); every red crate one the batch changed; after the lane's lint-fix 46 distinct lint sites left, too_many_lines 10 of them; no builder ran coverage (by design), batch to fixed median 36 min
command: grep '== static: .* == RED', the clippy -D notes and 'lines no test reaches' over l7r-lane/attempts/lane-*-1.log and their .lint-fix sidecars; the batch events' changes diffed for their crates
falsifier: what would reopen it - first-attempt lint or cover reds under 1 in 5 batches over 50 batches with no lever built
threshold: first-attempt static reds under 20% of batches (GUESS)
cost: none: not built here; the levers are filed as 477 T677 (function length in builder-checks), T678 (builder-side cover of changed crates), T679 (tests' poll loops), T680 (lint-fix rules and allows)
last-audited: 2026-12-16
cadence-days: 30
---
477 T672 measured why lane batches go red at their first attempt. Builders run neither lint (464 T153) nor coverage (451 T308,
T381), so no builder check passed the code that went red: none looked. Every red lay in a crate the batch changed. Of the lint the
lane's own lint-fix cannot mend, the 100-line function bar is the most frequent and needs no compile to check; the coverage reds
need a coverage run over the changed crates (one red lay outside the changed files). Which levers to build is left to the session.
