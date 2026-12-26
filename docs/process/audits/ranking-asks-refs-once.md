---
kind: adopted
title: a ranking asks git once where a branch stands
for: the lane worker, make builder-next, make builder-brief and the watchdog start far fewer git processes (standalone S1603)
measured: 2026-12-25
first-audit: the asks of where staging and develop stand in one make builder-next, by git's trace, and their share of all git calls by S1573's sampler
measurement: one make builder-next over the live state under git's trace - 595 git processes before, 297 of them asking where staging or develop stands; 354 after, 13 of them asking. One run of each, 80 minutes apart, the pool's state not the same. The seconds were not compared, the new code having run in an unoptimized build
command: GIT_TRACE=<file> make builder-next, then count the file's rev-parse lines that name refs/heads/staging, refs/heads/develop or a commit's :specs
falsifier: a ranking whose asks grow again with the features it reads, or a pick made on a tip of staging older than the ranking
threshold: more than 40 such asks in one make builder-next (a GUESS), or one such pick
cost: a branch that moves during a ranking is seen by the next one
last-audited: never
cadence-days: 30
---

`rust/guard/shared/os/src/ref_tips.rs`. Each ranking starts with nothing, so an answer is never older than the ranking. The walk that follows a
ranking, and the lane's list of open repairs, hold an answer for their own length too.

Not taken: the answer kept for some seconds across rankings in the lane worker. It saves a few asks a ranking, and a pick could then rest on a
branch that has moved.

S1728, 2026-12-25: reading at the commit a branch stood at had a cost. After a branch moved, each text kept from one ranking to the next
(`listed::of_root`) was read by git itself and not kept, until some other read listed the branch again. `of_root` now lists the moved
branch's spec root once, as it did before S1603. `a_moved_branch_is_listed_once_for_all_that_is_made_of_it` counts it, for six features'
texts asked twice after a move: 12 listings and 12 reads before, 1 and 6 after. The code from before S1603 passes that test too.

Whether S1603 made one `make builder-next` read more was asked on one clone where no branch moves, by a counting `git` put before the real
one, one run each, back to back: 67 `ls-tree` and 60 `cat-file` starts before S1603, 31 and 56 after it. It did not. One such run hardly
meets a moved branch, so this fix changed its counts by no more than they vary by themselves. The lane's runner keeps its listings between
rankings and can meet one at each; how often it does was not measured.

S1790, 2026-12-25: the texts got the same treatment. 57 of the 126 git starts of one `make builder-next` were `cat-file --batch`, one for each read of a
few files. `rust/guard/shared/os/src/objects.rs` now keeps one for the length of a reading. With the other repeats that S1790 took out, one run
started 127 gits before and 60 after, minutes apart. The processor time went from a median 5.6 s to 4.9 s in seven pairs of runs, at a load of 28 to 38.

Not taken: a git kept past its reading. Each would hold a process, and the lane's runner makes one ranking a sweep, so little is left to save.
A count of git starts above 100 in one `make builder-next` (a GUESS) would say that the readers have come to start their own again.

S1810, 2026-12-26: what was left was the ranking's own reading. The lane's step before the ranking parsed both logs, and the ranking parsed them
again; the standalone task files of a commit were parsed for each asker; two readers went through the pool's 50 MB log whole; and the check for
held trees whose builder ended went through all its lines for each tree. Each is now done once a reading (`rust/guard/shared/os/src/made.rs`,
`handout/idle.rs`, `builder_queue/repairs.rs`, `rust/gate/crates/task/src/lane_door.rs`). One `make builder-next`, by callgrind: 6.94 billion
instructions before, 4.96 after. By turns at a load of 50 to 60, seven pairs: a median 3.9 s of processor before, 3.2 s after, less in every pair.

Its cost: the largest memory of a run went from some 160 MB to 186 MB, for a second or two. A log's lines are no longer copied to their exact size
in a process that soon ends; that copy was a twentieth of the instructions. It would come back if memory, not processor time, were what a
ranking runs short of.
