---
kind: adopted
title: a small change's steps are timed and each dear one is a task - no step taken out or added
for: a 4-line change of a gate crate should take about 1 minute of machine time; what each step adds beyond that is named, and mended where it is
measured: 2026-12-25
measurement: 524 T71's 33 minutes, 804 s of them a build of the whole gate tool (S134 cut it since) and 451 s a compile of 23 crates and its wait; the same change today 39 s of make builder-checks with the build current, 22 crates in 46.9 s where one untouched file has a new time; hand-ins 62 s at the median of 402 (docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-25/s138-four-line-change/results.md)
command: python3 docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-25/s138-four-line-change/steps_by_load.py <tsv of utc and load>; python3 docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-25/s138-four-line-change/file_times.py <since>
falsifier: S166, S156 and S167 landed, and a 4-line change of one gate crate still takes over twice what results.md says a step should
threshold: a step over twice its first-principles time (the GM's words in S138's line; the times themselves are GUESS estimates)
cost: none: a measurement
last-audited: 2026-12-25
cadence-days: 30
covers: docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-25/s138-four-line-change/results.md
---

S138, the GM of 2026-12-25: "Why should a 4 line change take even 10 minutes?!" Decided: the hand-in (S166) and the crates compiled again at
unchanged content (S167) are each a task, the checks before the compile stay S156's, and the steps themselves stand as they are.
