---
kind: adopted
title: a filing asks git once for many files, and past a minute says what it is doing
for: a filing that closes long features ends in seconds, and a slow one is not taken for hung and stopped (standalone S1551)
measured: 2026-12-25
first-audit: the git processes of one filing that closes a feature of 100 files or more, and how many filings passed a minute
measurement: the filing of four closed features (some 1,250 files moved) replayed in a scratch clone under git's trace, debug builds, one run each at loads of 45 to 49 - 4,789 git processes, 139 s and 221 s of processor time before; 385, 87 s and 57 s after. The whole tree and `specs/` are each listed once for each of the filing's two commits. The tree it filed was the one that had landed.
command: GIT_TRACE2_EVENT=<file> make file-staged COMMITTED=1 on such a filing, then count the file's start events with no parent
falsifier: a filing's git processes grow again with the files it moves, or a filing is stopped as hung although it said its step
threshold: more than 1,000 git processes in one filing (a GUESS), or one filing stopped so
cost: one more thread in each filing, which sleeps
last-audited: never
cadence-days: 30
covers: EVERY
---

`EVERY` = 60 s (`rust/gate/crates/land_filing/src/file_staged/steps.rs`), the minute the task asks for. Not taken: a limit that ends a
filing, since both that were stopped were at work. The seconds are rough, the machine being busy.

The decisions' `refs.json` are told from the base's lists too, not from the whole tree (S1582): in a replay of five closed features (486 files,
measured 2026-12-25, load 42, debug builds by turns) that step took 9.5 s, 12.6 s and over 20 s before, and 2.9, 4.5 and 3.0 s after. The built gate,
timed then without that change, was stopped at 165 s still at work, 55 s of it making two scratch trees that stand already in the real clone; S1825
goes on with the rest.

Take the step line out if no filing
passes a minute in 30 days.
