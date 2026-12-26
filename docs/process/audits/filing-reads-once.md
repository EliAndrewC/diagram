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
measured 2026-12-25, load 42, debug builds by turns) that step took 9.5 s, 12.6 s and over 20 s before, and 2.9, 4.5 and 3.0 s after.

What a filing did once for each feature it does once for all (S1825). The same replay on 2026-12-25, debug builds by turns, load 21 to 36, the scratch
trees standing: 153 and 163 s before, 52, 63 and 28 s after; processor time 128 to 135 s, then 36 to 42 s; 884 git processes, then 550; the same trees
filed each time. The history is walked once, a tree is made by one write of the index, and a lay that `develop` refuses is asked again without
the features the refusal names, two rounds where there were eight. What is left, 7 to 16 times the 4 s worked out, is S1847's.

The built gate, which S1825 did not time, files the same replay in 19 and 23 s (measured 2026-12-26, `develop`'s kept release build under git's
trace, load 29 to 50). S1847 took out what it still did twice or a folder at a time: the claims are read twice and not three times, a scratch tree
is moved 5 times and not 6 and the nearest free one is taken, and 474 git processes stand where there were 550; the same trees filed each time. A gain in
seconds was not shown: five pairs of debug builds by turns, load 28 to 65, took 38 to 78 s before (mean 61) and 43 to 65 s after (mean 57). Time the
built gate at the next look. Not taken, each a reading the filing needs: the plan crate's reading of each feature (0.3 s a lay), the search for
pages that name a moved path (1.5 s), the three refreshes of `refs.json` (1.3 s), the walk of the history (0.7 s).

Take the step line out if no filing
passes a minute in 30 days.
