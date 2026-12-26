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
The day cut had to come first. S1796 took the lines, below. S1729 took the transcripts (transcript-rows-kept.md).

## The lines kept in a file while a report runs (S1796, 2026-12-25)

The lines were the largest part of what a week holds, about 100 of 256 MB. They are now written to a file in the temporary directory
(`rust/gate/crates/measure_where/src/measure/events/stored.rs`) and read back in order, and the booking holds one day of them. The file goes with the
report. Same week: highest memory 307 to 244 MB, the two reports the same byte for byte.

**It costs processor time**: 1,003 and 1,115 s against 806 s, both builds unoptimized, two runs of the new and one of the old at a load of 27 to 50. What it costs the
installed, optimized build was not measured. Look at that first if a report is felt to be slower.

Turned down: a finished day's booked minutes kept in a file. A landing read later moves a task's earlier minutes to its batch (`Ix::tiered`,
`Ix::pending`), so a kept day would go wrong with nothing to show it. What would change that: a booking that no later line can alter.

The memory stood at 178 MB once the week was booked, and the steps after that took it to 244. S1806 found why, below.

## The steps that searched a whole list for every row (S1806, 2026-12-25)

Each step of the same week was timed on optimized builds, by a print of the process's processor time and its `VmHWM`, set back at each step (`5` written to `/proc/self/clear_refs`).
One run of each side, at a load of 25 to 45. The two reports are the same byte for byte.

| step | processor time before, s | after, s | after, the transcripts' rows kept, s |
|---|---|---|---|
| the logs read | 29 | 31 | 30 |
| the transcripts | 106 | 108 | 21 |
| the runs | 44 | 4 | 6 |
| the booking of the days | 23 | 23 | 27 |
| the holds past the memory line | 6 | under 1 | under 1 |
| the report's text | 21 | 1 | 1 |
| the whole, without git's | 255 | 194 | 117 |

- **The transcripts**: the first two columns read all of them, about 10 GB, since neither build had rows kept under its stamp (transcript-rows-kept.md). Two builds whose stamps differ
  write over each other's rows: 6,000 of 9,200 were lost to another build within the hour (S1865). `columns.rs` left the stamp, so fewer edits change it.
- **The runs**: every run was looked at for each line of a carry.
- **The text**: every cell of the ledger was looked at about ten times for each of 1,564 landed tasks. The ledger is now kept in the order of its keys.
- **The holds**: every refusal was compared with every later row of the pool's log.
- **The rise in memory** was one line, which made a set of the features by `collect`: the standard library's `BTreeSet` and `BTreeMap` put all they are given in a list first.
  Over a window's lines, put them in one by one. The highest memory went from 234 to 205 MB (203 with the rows kept): about 190 after the booking, and what the text adds.

What S1796 cost an optimized build is not settled: 243 s before it and 255 after, one run each of two different compiles.

The log lines read anew by every report went with S1851, below. The memory held by the transcripts and the runs went with S1871, at the end.

## The logs' lines kept from one report to the next (S1851, 2026-12-26)

Every report read every log from its first byte, 1.1 GB, whatever its window. The lines are now kept
(`rust/gate/crates/measure_where/src/measure/events/kept_lines.rs`) in `<common>/l7r-cache/lines-<log>-<stamp>.kept`, in blocks of about 1 MB of the log, each with its least
and greatest time. A report reads the blocks that touch its window and what each log gained since.

The step alone, the old reader and the new by turns in one unoptimized program over the live logs, on 2026-12-26 at a load of about 40:

| the lines since | before, s of processor time | after, s | lines given after |
|---|---|---|---|
| 2026-12-25T12:00Z, two turns | 41 and 36 | 3.5 and 2.9 | 205,000 |
| 2026-12-22T13:00Z, one turn | 93 | 7.4 | 846,000 |
| 2026-12-16T13:00Z, one turn | 129 | 13.3 | 1,288,000 |

The old reader was given the stream's end, 2026-12-25T13:00Z, and gave some 75,000 lines fewer in each window (129,000, 770,000 and 1,212,000). The new one was timed
as a draft that did not yet cut the stream there, so its times are for more lines, not fewer.

The whole report, by unoptimized builds of the code before and after, at a load of 26 to 132. The reports of a window are the same
by their hash, but for one run that differs in one number, the recorded count of builder places, a setting changed between the runs.

| window | what the run found kept | before, s of processor time | after, s |
|---|---|---|---|
| one minute, none read back | the transcripts' rows | 83 (1,258 MB read) | 24, 42 and 58 (181 to 183 MB) |
| the same | not all of those rows | 96, 98, 99, 115 and 117 (1,746 to 1,759 MB) | 46, 54, 70 and 74 (660 to 669 MB) |
| the same | nothing, the first report of a stamp | - | 319 and 345 (1,753 to 1,760 MB) |
| three hours, six read back | the transcripts' rows | 138 (2,105 MB) | 96 and 111 (1,026 and 1,035 MB) |
| the same | not all of those rows | 158 (2,725 MB) | 122 and 135 (1,438 and 1,934 MB) |

The highest memory over one minute was 44 to 49 MB before and 46 and 47 after, over three hours 75 and 80 before and 75 and 79 after. Two earlier builds of the change held up to 53: they
still built the stream's lines past the window's end.
Of the same work, one run took up to four times the processor time of another at this load, so the bytes and the turns say more than two single runs do. The installed,
optimized build was not measured: S1806 had 29 to 31 s for this step of a week.

- **The first report of a stamp** parses every line of every log: 169 s for the step on the unoptimized build, where the next took under 4, and it holds no more
  than any other report, since a block is written as it is made and those that stay are copied from file to file. The stamp is of `kept_lines.rs` and `packed.rs`.
- **The lines kept** are 155 MB for 116 logs. Builds of two stamps keep theirs apart; a third takes the place of the one written longest ago.
- **Falsifier of this part**: a report that differs from the same report with every `lines-*.kept` file taken away. One such difference takes the kept lines out.
- **Turned down**: the lines kept as JSON, which every report would parse again; and a file a day, since a line written late would have its day's file opened again.

## The runs let go before the text is made (S1871, 2026-12-26)

The runs one by one and the calls' commands were held to the report's end, though the wait on a landing is the last thing that reads them
(`waited_last`, `task_time/gathered.rs`). They are now let go there. The week to 2026-12-25T13:00Z with 48 hours read back, unoptimized builds, one run a side at a load of
24 to 51, the memory printed after each step as S1806 did; the reports are the same byte for byte, 11.3 MB.

| highest memory, MB | before | after |
|---|---|---|
| the lines, transcripts and runs read | 192 | 192 |
| the booking | 198 | 200 |
| the report's text | 213 | 174 |
| the whole | 213 | 200 |

What the booking's end held before, 158 MB in use: the runs 42, the texts every line shares 42, the two ledgers 41, the set-aside lines 23, the pool's logs 7, the commands 2. The rest of the
198 is some 28 MB freed and not given back, and the program's own pages.

- **The commands are 2 MB, not most of 84**: they are cut short (`program::kept`) and their texts shared. The task's 84 MB were mostly the session's calls, 34 MB, let go before the booking already since S128, and memory freed and not given back.
- **Turned down: only the commands of the window's own runs kept.** It would save under 2 MB. What would change that: commands over 10 MB (GUESS).
- **Turned down: freed memory given back after the transcripts and after each booked day.** Tried in a run of its own: the highest of those steps was 191 and 199 MB with it, 192 and 200 without.
- What sets the highest now is the booking, which needs the runs. Less of it means a smaller run or a smaller ledger.
