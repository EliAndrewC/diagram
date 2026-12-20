---
kind: adopted
title: what builders recover from, counted by cause, and which refusals earn a fix
for: a refusal that stops correct work, or that names no command its builder can use, is found by counting and mended; one that names a working command stands
measured: 2026-12-20
measurement: 60 tasks done 2026-12-19T01:35Z to 13:35Z (docs/records/measurements/2026-12-20/494-t88-recovery-causes/results.md) - 415 of 2,560 builder turns and 73.0M of 438.9M tokens followed a true refusal or failure; the five largest causes: 103 plan reads, 93 writes outside the tree, 54 wrap-up band refusals, 31 of make decide, 26 guard files written from the shell
command: python3 extract.py <out.json>, then python3 causes.py <out.json>, both in the record's directory (they read the builders' transcripts and the tb12 reader's files); make guard-log GUARD=<name> SINCE=<date> EVENT=blocked for the guards alone
falsifier: the same causes as frequent once 497 T80, T81 and T82 are on develop
threshold: any of the three above a quarter of its count here over a like number of tasks (GUESS)
cost: the turn after each refusal, about 176,000 tokens on average, most of them cache reads
last-audited: 2026-12-20
cadence-days: 30
---

494 T88. Filed, each for a refusal of correct work: 497 T80 (an unfilled plan stub is refused and not printed), T81 (a scratch file
under `/tmp` with the task's own prefix), T82 (the band refuses programs that only read), and, outside the five, T83 (a permission
prompt no one answers). Left as they are: `make decide`, whose findings each say their fix, and the guard-file rule, whose refusal
names the marker that passes it. The share reported before, 12.6% of turns, counted only the last result of a parallel batch.
