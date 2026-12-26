---
kind: adopted
title: what the reports of time read of a transcript is kept beside it, so that a later report reads only what was added since
for: whoever asks make task-time, tier-counts, measure-compare, where-time or task-progress waits less, and the builders beside it keep the processor and the disk
measured: 2026-12-25
measurement: a builder's own builds (not optimized) of develop at 84e5bf0b73 and of S1729, one window by turns, the 24 hours to 2026-12-25T21:21Z with 48 hours read back, at a load of 24 to 59. Old code, two runs - 921 and 630 s of processor time, 10.50 and 10.20 GB read, 216 and 211 MB at its highest. New code with the rows kept - 667 s, 2.50 GB, 211 MB. New code with none kept yet - 912 s, 10.13 GB, 210 MB. The report byte for byte the same in all five runs. The old code's two runs differ by more than the gain, so a day's processor time does not show it. One hour with one read back, where the transcripts are more of the work, four turns each - 66, 79, 74 and 70 s of processor time on the old code against 58, 58, 67 and 56 s on the new, 2.02 against 1.33 GB read, the report the same in all eight. The rows kept for the window's 6,400 transcripts of 8 GB are 30 MB
command: l7r-gate measure task-time --root . --since 2026-12-24T21:21:00Z --until 2026-12-25T21:21:00Z --back 48h, run twice, its rchar, VmHWM and processor time read from /proc and getrusage
cost: 30 MB of kept rows for three days of transcripts, for each of the last two stamps, gone with their session's directory; one whole reading after an edit of a source that decides a row
falsifier: a report over kept rows that differs from the same report with every l7r-kept-rows directory taken away
threshold: one such difference (it takes the kept rows out)
last-audited: 2026-12-26
cadence-days: 30
covers: SOURCES
---

# What a report read of transcripts that had not changed

A transcript is only ever appended to, and each report read every one of its window from the first byte. The rows are kept in
`<session>/l7r-kept-rows/<stamp>/` (`rust/gate/crates/measure_where/src/measure/where_time/columns/kept_rows.rs`), read back by the guards' own reader of a grown
transcript, and trusted only under the stamp of the sources that decide them.

Left: a session with no directory of its own is read whole, 402 of them and 0.47 GB in that window, which is nearly all that the step still reads. Turned
down for its size and because its rows would outlast its transcript. What would change that: such sessions holding a fifth of the transcripts' bytes (GUESS).
The memory of a report did not move: its lines are held to the end, which S1763 takes (task-time-memory.md).

## Two builds that report in turn (S1865, 2026-12-26)

Until then a transcript had one kept file whatever the stamp, so two builds of different stamps wrote over each other's rows and each read every
transcript whole again: 6,000 of 9,200 files within an hour (S1806). It is ordinary use. Trees run kept builds of different commits, and a
builder of these crates runs their own: at 00:40 the shared build wrote 110 files again that a builder's build had written after midnight. The
stamp of develop, new at 19:31 on 2026-12-25, changed at 22:07, and S1806 changed it again.

Each stamp now has its own directory, and a new one takes away all but the last used of the others. Four reports of one six-hour window with six
hours read back, in turn, at a load of 27 to 33: the new code's own build (not optimized) took 165 s of processor time with no rows kept, and 110 s
after the shared build had reported between. The shared build, older than this change, took 55 s and then 50. The four reports were the same byte for byte.
A build older than S1865 still writes its files beside the directories; the next new stamp takes them.

Turned down: a third stamp kept, 48 MB more for nine days of transcripts, since no hour was seen with three builds in turn. What would change that:
three stamps written in one hour, seen in the times of the directories.
