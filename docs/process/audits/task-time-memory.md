---
kind: adopted
title: make task-time and tier-counts hold no log whole - git's patch logs are read a file at a time, the lane's a line at a time - and task-time looks up what it searched for again on every line
for: a report over a week runs beside the builders in a third of its time, and a day's no longer rises over a gigabyte
measured: 2026-12-25
measurement: optimized builds of the code before (develop at bbb01dba1d) and after, one window each. At a load of 27 to 44, 24 hours to 2026-12-25T21:21Z with 48 hours read back - highest memory 1,293 to 201 MB, 505 to 253 s, processor time with git's 415 to 171 s, the two reports byte for byte the same. 7 days to 2026-12-25T13:00Z with 48 hours - 454 to 314 MB, 1,084 to 317 s, 892 to 254 s (the before is S128's own run, at another hour's load). make tier-counts over the same 24 hours, both builds side by side - 352 to 166 MB, 229 to 226 s, 125 to 122 s of processor, the report the same
command: l7r-gate measure task-time --root . --since <ISO> --until <ISO> --back 48h, its VmHWM read from /proc each second
cost: none to a builder; one more git call a report
falsifier: a report's highest memory again passes the memory left once its lines are read (its `load` step) by more than its runs and booking take, or a step's processor time grows faster than the lines of its window
threshold: 400 MB for a day's report (GUESS: twice the 201 measured), or a week's past 460, S128's bar
last-audited: never
cadence-days: 30
---

# What held the memory and the time of `make task-time`

The rise was `ticked::ticks`: it held the whole of `git log -p` over `specs/`, about 300 MB for the three days to 2026-12-25T21:21Z, and copies of
it as lines. The slow steps each searched a whole list again for every line or row: the carries, the gates, the hand-ins' lines, the pool's log and
the lane's runs.

`make tier-counts` held the lane's 18 MB log and the pool's as JSON objects at its end, copied for each column. It keeps the fields its counts ask. Its time
did not fall: files are still being read until 205 of its 226 s, so the steps cut here are a small part of it (measured 2026-12-25, the bytes read
looked at every second). Its 166 MB are the event lines, 108, what the transcripts add, 27, and the runs and batches, 31.

## The booking cut at each day's end (S1763, 2026-12-25)

`task-time` booked the whole window at once, and twice: the window, and the window with the hours read back. It now books a UTC day at a time
(`task_time/book/days.rs`), in one walk that gives both. Over the same week, two unoptimized builds side by side: highest memory 334 to 309 MB, processor
time 723 to 650 s, 826 to 753 s by the clock, the report byte for byte the same. The booking adds 35 MB now, where it added 60: the two ledgers and its index
of runs and agents, which no cut makes smaller.

Not taken there, with its figure: each finished day's minutes kept in a file, and its lines let go, which would bring a week to about 40 MB (GUESS, from
what the report prints). Against what a week should take (22 s, 22 s of processor time and 40 MB, each a GUESS of S1543), the installed build stands about 15, 8 and 8 times
above (GUESS, its 376 and 208 s before the cut less the tenth saved). 277 of the 309 MB are held before the booking begins, by the readers of lines, runs and calls that need more than one day of them.
The day cut had to come first. S1796 has the rest. S1729 took the transcripts (transcript-rows-kept.md).
