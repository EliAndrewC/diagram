---
kind: adopted
title: the pool-idle Stop's ranking kept across Stops while no input it reads changes
for: a coordinator's pool-idle Stop over unchanged state names its pick in a fraction of a second instead of ranking again, the same verdict
measured: 2026-12-09
measurement: 477 T335: the coordinator's real Stop (`--only pool-idle-hooks`, `L7R_BUILDERS=12`, the guard's own seconds from stop-timing.tsv), before and after binaries alternated at load 25-33 - before 1.15-2.52 s (12 runs, median 1.33), served kept 0.23-0.91 s (11 runs, median 0.26), ranked afresh 1.23-2.39 s (6 runs, median 1.35) beside 1.15-1.93 s (median 1.22) before in the same series; an upper bound of 72 of 222 consecutive Stop pairs (2026-12-09 from 12:00Z) with no write to the pool log, the lane log or a ref between them
command: make rust-test CRATE=rust/guard/shared/queue ONLY=builder_queue::tests::kept
falsifier: a kept ranking served whose verdict differs from a fresh ranking over the same inputs (an input the print misses), or a day's Stops whose served share is so low that the misses' added walk outweighs the hits (the median of all pool-idle Stops rises)
threshold: one differing verdict (it reopens the print's inventory); the day's pool-idle median above its median without the reuse
cost: the print's walk and the kept file's write on a miss (about 0.1 s, in the pool-idle row of stop-timing.tsv); a 6.4 MB file under the common directory's l7r-cache/
last-audited: 2026-12-09
cadence-days: 30
covers: RACY_SECS
covers: HELD_SECS
---

477 T335 (`rust/guard/shared/queue/src/builder_queue/policy/kept.rs`): the ranking is written beside a print of every input it reads -
the inventory an `LD_PRELOAD` trace of the coordinator's real Stop gave on 2026-12-09, with the reading modules' file names - and
served again only where every printed path still stats the same (size, modify and change times, inode), every ref reads the same,
the lane's two runner locks are held or free as printed, the same passes are lapsed and the binary is the same. A ranking that read a
feature's event log for a landing's day is never kept. RACY_SECS, 2 s, is a GUESS knob: a print whose newest file is younger than it
is used for its own Stop alone, since a write in the same timestamp tick as the print could leave a file's times and size as printed.
Weighed against the task line's other choices: a ranking written by its writers (every writer of every input, git's included, would
have to write it) and the bar restated for this rule (left to T339, which carries the Stops whose inputs moved).

The lane's runners keep their ranking and their walk in memory (2026-12-23): about 15 s of processor time for a pick whose inputs changed, 0.5 s for one whose did not. `HELD_SECS` (60 s, a GUESS) bounds how long a free tree waits on an answer that was wrong when it was made.
