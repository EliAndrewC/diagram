---
kind: declined
title: a builder's brief that names the code files its task touches
for: S2552, "a builder's brief names the places in the code its task touches", to spare the half of the code read that is never edited
measured: 2026-12-28
measurement: 20 past tasks, their lists made from the title, the rule's PROCESS lines and git log - 24 of 192 edited files named in ten names a task (60 tasks: 81 of 621); in the same 20 builders' transcripts 8 k of the 414 k tokens of never-edited code were read before an edited file was open (docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-12-28/s2552-files-named/results.md)
command: python3 -I docs/process/BUILDER_BRIEF_FROM_TOOLING/measurements/2026-12-28/s2552-files-named/trial.py . 2026-12-26T00:00 2026-12-28T17:00 20 <dir>, then reads.py <dir>
falsifier: what would reopen it - builders reading much code before they find the place they edit, with a source that names that place
threshold: a quarter of the never-edited code read before the first edited file, and half of the edited files named in ten (GUESS)
cost: none: measured, not built
last-audited: 2026-12-28
cadence-days: 30
---

The task rested on one figure: half the price of the code read by name is for files the run never edits. That is so here too, 414 k of
815 k tokens. But the builders were not looking for the place. Eighteen of twenty read no other code file before one they went on to
edit, and read the rest to learn how the code around it works. A list of the files to edit does not answer that, and the list we can
make is wrong seven times in eight.

Not tried: a list of the files worth reading, as against those to edit. Nothing in the three sources tells the one from the other.
