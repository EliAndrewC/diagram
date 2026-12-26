# What the critical build slot did for promotion's waits and for memory (494 T06, 2026-12-25)

477 T676 kept one build slot for the correctness tier, so that a promotion would not wait behind builders' builds. Did the tier's waits fall,
and does the extra build cost memory? Read 2026-12-25 ~13:30Z, read-only, from the usage log, the lane's log, the slots' marks and the
memory samples.

## The answer

- **It ended the waits it was built for.** From its first promotion until 477 T706 landed, no cargo call of the tier's checks waited for a slot.
  Its tool builds still did, and T706 gave them the slot too.
- **The tier waits as large a share of its runs as before, now for a compiler place.** 13.2% of its run time from 12-20 to 12-24, 12.9% before
  the slot. Since 494 T22 a build has a slot at once and queues for one of the 8 compiler places instead.
- **It costs no memory that shows.** With the slot held the memory in use is 0.06 GiB higher at the same number of compilers and trees.
- **So it stays**: nothing here asks for `L7R_BUILD_SLOTS_CRITICAL=0`. By itself it no longer decides who waits: the places do.

## The tier's waits

Every run of the correctness tier (`run` events of `lane.jsonl`), and each `slot-wait` line of its tree. A wait for a slot and one for a
compiler place write the same line. "Waited" counts overlapping waits once, inside the runs. A promotion ends only when its run does, so
these minutes are ones the work may wait on; whether each wait lengthened its run was not measured.

| window (UTC) | runs | run, min | waited, min | share of the runs | mean a run, min | 90th percentile, min | longest wait, s |
|---|---|---|---|---|---|---|---|
| before: 12-10 00:00 to 12-17 03:31 | 807 | 3,322 | 429.9 | 12.9% | 0.53 | 1.58 | 658 |
| T676 alone: to 12-17 11:38 | 41 | 341 | 97.5 | 28.6% | 2.38 | 6.53 | 1,332 |
| with T706 and the compiler places (T700): to 12-20 05:38 | 360 | 2,024 | 291.4 | 14.4% | 0.81 | 2.23 | 592 |
| slots no longer waited for (T22): to 12-25 00:00 | 604 | 5,119 | 675.0 | 13.2% | 1.12 | 2.90 | 868 |

- A few snapshots ran twice (807 runs before the slot are 778 snapshots), so a snapshot's mean is a little over a run's.
- The median run waits nothing in three of the four windows. In T676's eight hours alone it waited 0.46 min.
- By who waited, as a count and the sum of the waits in minutes:

| window | cargo calls of the checks | tool builds |
|---|---|---|
| before | 180, 102.4 | 385, 372.4 |
| T676 alone | 0, 0 | 76, 101.4 |
| with T706 and T700 | 353, 179.4 | 232, 166.7 |
| T22 on | 1,640, 681.1 | 269, 131.2 |

- **Slot or place?** By the notices in the kept run logs (a notice comes after 60 s), 46 of 840 logs before the slot named a build slot. Since
  about 12-20 1 of 660 did, and 80 named a compiler place.
- **By day** the share runs from 5.2% (12-22) to 24.5% (12-17), so a day proves nothing. 12-24, the day an idle critical place was first lent,
  waited 58.7 min against 196.6 on 12-23: the lending's falsifier (`docs/process/audits/build-slot/part-8.md`) did not fire.

## Who held the two critical places

Not known. A build's first place is marked in `holds.jsonl`, but not one it grew by, nor any release. The last build marked on places 0 and 1
as each of 911 waits began (526.2 min, from 12-21 12:51Z):

| last marked on the two | waits | min |
|---|---|---|
| the tier on both | 588 | 342.1 |
| a builder and the tier | 84 | 61.7 |
| develop's tool refresh and the tier | 72 | 48.1 |
| two builders | 54 | 29.8 |
| a builder and the refresh | 43 | 21.2 |
| the refresh on both | 21 | 12.3 |
| one or both not marked | 49 | 11.0 |

A tier marked on both had mostly given them back: runs of the tier seldom overlap (0.3 of 148.2 min of waits, 12-23 19:48Z on). Critical builds
that had grown onto them are the likely holders, a GUESS. At most the 173.1 min with a builder or the refresh on one were behind a first
place of theirs.

## Memory

Memory in use is the containers' shared slice (anon and kernel), sampled every 10 s or so. The slot was held in 63% of the samples. Its holds
are on file from 12-20 02:13Z alone. Samples at the 10 GiB limit only.

| | samples | median GiB | 99th percentile | peak | at 9.0 GiB or more | at 9.3 or more |
|---|---|---|---|---|---|---|
| before the slot, 12-16 06:44Z to 12-17 03:31Z | 7,058 | 5.11 | 8.75 | 9.73 | 34 (0.5%) | 15 |
| T676 alone, 12-17 03:31Z to 11:38Z, held or not | 2,721 | 6.48 | 8.62 | 9.53 | 7 (0.3%) | 3 |
| from 12-20, slot held | 18,271 | 6.25 | 9.56 | 9.89 | 751 (4.1%) | 406 |
| from 12-20, slot not held | 10,563 | 6.00 | 9.53 | 9.91 | 355 (3.4%) | 181 |

At 10 to 14 compilers, the row 477 T621 named:

| | samples | 99th percentile | peak |
|---|---|---|---|
| 477 T621, 12-15 to 12-16 | 600 | 9.09 | 9.64 |
| T676 alone | 149 | 9.34 | 9.53 |
| from 12-20, slot held | 2,398 | 9.64 | 9.86 |
| from 12-20, slot not held | 814 | 9.71 | 9.85 |

- **The peak passes T621's 9.09 and the kill line of about 9.3, but no more with the slot held than without.** At the same number of compilers and
  trees (17,143 held samples matched) held is 0.06 GiB higher, and the share at 9.0 GiB or more 0.09 points.
- **What rose is something else.** On 12-20, 12-21 and 12-25 at most 0.2% of the held samples reached 9.0 GiB, on 12-22 to 12-24 9.6 to
  12.6%, at much the same compilers (7.3 to 7.6 on the mean, against 6.3 to 8.7). 494 T01 found memguard's kills rising on the same three days.
- **Against the per-crate peaks** (477 T664): its largest crate took 1.46 GiB, so a slot adding one such compile would add up to that. Since T700
  it adds none: a critical build's compilers come out of the same 8 places. T664's crates have been split since, and were not measured again.

## What follows

- **494 T07**, which waits on this answer: the tier does still wait, but most of T07's steps exist. Critical builds go first (`critical_first`), a
  builder's gate build before the rest (`gate_build_first`), the pre-warm is gone (519 T77), and the places took the job counts' place (477
  T700). What is left of it is the wait line, and whether two critical places are enough.
- **The lever priced**: at the most the 675 min over 4.8 days, 1.12 min a run, if a critical build never waited. S130 first makes a
  wait name who holds the two places, then ranks a third critical place against taking the refresh off the two. Without the names neither can
  be told apart.

## Method and limits

- `python3 -I pull.py`, then `waits.py`, `tokens.py` and `memory.py` (`out.txt` holds their output); `waits.py <day> ...` gives days. `pull.py`
  leaves its cuts in `/tmp`.
- The windows start at the first promotion of each commit: check-2982 (T676), check-3012 (T706 and T700 together), check-3358 (T22).
- All runs, waits and samples on file are read, none sampled. T676 alone is eight hours, and the builder count, the crates and the tier's checks
  changed between the windows, so a change of share is not shown to be the slot's doing.
- 710 of 5,818 critical holds have no closing line within a minute and count as not held. A hold is taken to end at its next closing line.
- `make task-time` gave nothing: its run over 24 h did not end in 170 s and took 2 GiB. It reads the same lines.
- The count of notices, the overlap of runs, the snapshots and the T676-alone memory rows came from one-off reads of the same files, not kept.
  The notices' windows were a little different: to 12-17 03:38Z, and from 12-20 09:00Z.
