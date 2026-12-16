---
kind: declined
title: folding staging's bookkeeping commits - a task filing riding the session's next commit, file-staged's syncs one per filing
for: 477 T616, "measure first whether the count costs anything (the tier's bisection steps and promotion minutes against commits vs hand-ins over the last 3 days)"
measured: 2026-12-16
measurement: docs/records/measurements/2026-12-16/477-t616-bookkeeping-commits/record.md - 2026-12-13T13:27Z to 2026-12-16T13:17Z, 388 correctness snapshots, 837 changes promoted of which 223 hand-ins; snapshots of filings, refs.json and syncs alone 24, 11.8 of the tier's 1,563 minutes (0.8%), median 0.3; 6 bisections ran 13 prefix runs (83.4 minutes), the commit count's bound 24 runs against hand-ins alone 15, so the count cost at most 3 runs measured (~19 minutes) and 9 at worst (~58 minutes)
command: python3 -I docs/records/measurements/2026-12-16/477-t616-bookkeeping-commits/count.py <since ISO UTC>
falsifier: what would reopen it - snapshots of filings, refs.json and syncs alone taking over 5% of the correctness tier's minutes over 3 days, or bisections running more prefix runs than ceil(log2 hand-ins) by over 5 runs in 3 days
threshold: 5% of the tier's minutes, or 5 extra prefix runs, in 3 days (GUESS)
cost: none: not built
last-audited: 2026-12-16
cadence-days: 30
---
477 T616 asked whether staging's bookkeeping commits (task filings, file-staged's sync commits, regenerated refs.json) cost the
promotion anything. Over 3 days they did not: a snapshot of them alone runs in a median 0.3 minutes, as a run's time follows the
crates its changes touch, and the bisections ran no more prefixes than the hand-ins alone bound in 4 of 6. The 183 snapshots of
merges and reverts with no hand-in (234.2 minutes) carry code and are no lever's of the task line.
