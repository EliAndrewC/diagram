---
kind: declined
title: a lane repair skips no review and narrows no check, because neither is where its minutes go
for: the minutes a repair holds promotion are cut where they are spent - no builder on it, nothing to build, tools built again - and not by dropping its review or its callers' compile
measured: 2026-12-22
measurement: 102 single repairs since 2026-12-14 (docs/records/measurements/2026-12-22/501-t58-repair-minutes/results.md) - 1,183 of 3,698 minutes with no builder at work; 16 repairs ended with nothing to build; 65 plan reviews at a median of 0.6 minutes; 8 of 86 hand-ins changed tests alone, their reviews 5 minutes in all
command: python3 list.py, tr.py, phase.py, cons.py, deep2.py, tip.py, rev.py, in the record's directory, run from /tmp/501-t58-w
falsifier: the same reading a week on, with plan reviews taking a tenth or more of the repairs' minutes with a builder at work
threshold: a tenth (GUESS)
cost: about half a minute of review a repair, and about 8 minutes at most of compiling outside the crates the red named, on a code repair
last-audited: 2026-12-22
cadence-days: 30
---

501 T58, on the GM's question of 2026-12-21: why a builder fixing two tests takes 30-60 minutes. The cures filed from it are named in
the task's plan section.
