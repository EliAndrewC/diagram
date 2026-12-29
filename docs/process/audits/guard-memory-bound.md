---
kind: adopted
title: a hook's call of the guard ends by itself past 500 MB, and is asked again through no other copy
for: one guard's faulty reading cannot take the containers' shared memory, and leaves a record that sends its cause to be mended
measured: 2026-12-26
measurement: on 2026-12-26 one command of 7,800 characters took l7r-guard PreToolUse to 5.2 GB and the main checkout's copy, asked in its place, to 6.4 GB (S1833's title); the same input replayed under `ulimit -v 1000000` aborted at 991,292 kB after 3.6 s, and an ordinary command's call peaked at 14,356 kB (`/usr/bin/time -v`); the guard log held no `past-bound` entry, the event being new
command: grep -rl '"past-bound"' ~/.claude/guard-log | wc -l
falsifier: it ends a call whose reading has no fault, or it never fires while a guard is again killed for memory
threshold: 1 past-bound entry whose guard, read, holds what its input needs, or 1 l7r-guard killed for memory by the machine (GUESS)
cost: one atomic addition or subtraction for each piece of memory the guard asks for or gives back; no process, no message
last-audited: 2026-12-26
cadence-days: 30
covers: rust/guard/shared/os/src/bounded.rs
covers: rust/guard/shared/text/src/room.rs
covers: rust/guard/shared/text/src/braces.rs
covers: rust/guard/shared/event_log/src/guards/event_log_hooks/read.rs
covers: BYTES
---

S1833. The rule is `HOOK_AND_GUARD_BRANCH.over_bound_passes`, which says why the call goes through and why no second copy is asked. The
bounds beside it, on a word's braces and on the values put into a text, take away the growth that was seen.

## The first calls it ended (S1870, 2026-12-26)

Four `past-bound` entries between 06:14:11Z and 06:36:21Z, each a command ending in `make decide`. The first was taken for a fault
in reading its long heredoc, which was not the cause. At a `make decide`,
`static-runs-hooks` parsed every row of the feature's event log, 62 MB on disk and 557,764 kB held, measured 2026-12-26 (`/usr/bin/time -v`).
That guard and the two other readings like it now go through `pick_jsonl`, which holds one line at a time and the rows asked. The bound did
its work: the entries named a reading at fault, and the calls were let through. Until S1870 is promoted a
`make decide` can add more of the same; an entry logged after that is a new reading to mend.

`BYTES`, 1 MiB, a GUESS (`braces.rs`, S2255): the most written while one word's braces are spread. Too low where a real command's word is left
unspread, so that a guard misses a path in it.
