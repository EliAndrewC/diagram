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
covers: rust/guard/src/bounded.rs
covers: rust/guard/shared/text/src/room.rs
covers: rust/guard/shared/text/src/braces.rs
---

S1833. The rule is `HOOK_AND_GUARD_BRANCH.over_bound_passes`, which says why the call goes through and why no second copy is asked. The
bounds beside it, on a word's braces and on the values put into a text, take away the growth that was seen.
