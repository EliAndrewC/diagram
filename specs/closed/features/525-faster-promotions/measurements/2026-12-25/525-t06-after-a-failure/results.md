# Where the time goes after a failed promotion (525 T06, 2026-12-25)

The GM's fourth point: measure the time after a failure, and mend only what shows. 66 of the 521 batches run from 2026-12-22T00:00Z to
2026-12-25T21:14Z failed, and all 66 were read. (The task counted 64 of 517 at 19:09Z.)

## The answer

**The gap of 2026-12-25 was a wait for a repair.** Of its 23.8 minutes, 19.2 went to waiting for r716, because a change built on the one taken
out held everything behind it. No lock held it.

**That is rare.** Over all 66 failures such waits are 1.7% of the time. Most of it is spent testing: the next batch 44%, the search for the
bad change 17%, the rest of the failed run 12%, and asking `develop` 7%.

**Two fixes are filed**, T07 and T08. T05, already planned, meets two of the other large parts. For the largest part no fix is filed.

## The gap, 13:13:05Z to 13:36:53Z

| from | to | seconds | what |
|---|---|---|---|
| 13:13:05 | 13:13:40 | 35 | the repair's builder is started, the runner waiting for it |
| 13:13:40 | 13:14:33 | 53 | the runner looks at `staging`, and finds that 527 T23 waits for r716 |
| 13:14:33 | 13:14:40 | 7 | waiting for the repair |
| 13:14:40 | 13:14:52 | 12 | the runner starts again as its newer build |
| 13:14:52 | 13:34:00 | 1,148 | waiting for the repair |
| 13:34:00 | 13:36:53 | 173 | r716 is on `staging`; the runner looks again and takes its snapshot |

They add to 1,428 seconds, the whole gap.

- **The waits on locks were not the runner's.** The log's rows name the locks of b6 and b3, and call the waiter the runner. The watch
  (`lane_batch/src/lock_wait.rs`) looks at every process under the runner, and the builders it starts are under it. The snapshot was cut from a tip
  read before 13:35:02Z, when the next change arrived, while the 767 s wait on b3 ran until 13:35:42Z: so the runner was at work during it.
- **The last 173 seconds** are above what a look needs. At least 111 of them came after the tip was read. What filled them is not recorded.

## All 66 failures

Failures before the same promotion are one stretch, its time counted once: 46 stretches, 1,365.2 minutes, and the parts add to 1,365.2. All of
it is time `develop` waits. From a failed test to the next promotion takes a median 23.5 minutes, a mean of 28.0, at most 112.1.

| part | minutes | share | median | largest | what it should take | what is done |
|---|---|---|---|---|---|---|
| the next batch's run | 603.0 | 44.2% | 9.0 | 61.1 | the changed crates' build and tests | nothing filed, see below |
| the search | 237.7 | 17.4% | 3.5 | 42.4 | a run for each halving | T07; S1302 and S1303, filed before |
| to the run's end | 169.8 | 12.4% | 2.4 | 25.2 | nothing need wait for it | T05 |
| sorting out, between steps | 107.9 | 7.9% | 1.1 | 11.7 | seconds: one run's lines read | T08 |
| `develop`'s answer | 94.8 | 6.9% | 2.5 | 7.6 | one crate built, and the failed tests | T05 |
| the next snapshot | 65.8 | 4.8% | 0.5 | 21.9 | seconds: a look at `staging` | left, under 5% |
| the repair builder's start | 27.9 | 2.0% | 0.8 | 8.7 | nothing: it can start beside | left |
| the wait for a repair | 23.5 | 1.7% | 0.1 | 19.2 | the repair's own work | left |
| the runner stopped | 19.9 | 1.5% | 0.5 | 3.6 | seconds | left |
| the taking out | 10.1 | 0.7% | 0.2 | 1.3 | seconds | left |
| the promotion itself | 3.8 | 0.3% | under 0.1 | 0.7 | seconds | left |
| nothing new to test | 0.9 | 0.1% | 0.5 | 0.8 | - | left |

Medians and largest are over the stretches that have the part. No time was left unexplained by the log's rows. "Sorting out" is a remainder all
the same: what the runner does between two rows of one failure is not logged.

- **The next batch's run.** 390.6 of its minutes were compiling alone. 65 batches began in these stretches: 38 passed (median 8.4 minutes, where
  all passing batches have 3.1), 20 failed again (153.5 minutes up to their failed test) and 7 were cut off (65.5). One suspicion was
  tested and is false: that the next batch compiles again what did not change. Of 152 minutes compiling crates the failed batch had built too, 12
  were for crates where nothing they are built of had moved. Compiling less in general is not this feature's (the GM, 2026-12-25).
- **The search.** `staging`'s tip was asked 21 times whether it still failed, 58.7 minutes in all, each time with the whole crate's tests. 11
  answers were a pass. The good parts of batches took 81.8 minutes to test in 26 runs, and those moved `develop`.
- **Sorting out.** From the run's end to the row that names suspects took a median 29 seconds, at most 295, and 35.7 minutes over 57 failures.
  In that time the runner reads all 115 event logs, 1,088 MB; 9 of them had been written in the last quarter hour. Reading the bytes alone took
  11.4 seconds here, and it parses 1.1 million lines besides. The other 72 minutes or so are not taken apart.
- **Locks.** 69 of the 74 waits that ended in these days, 391.8 minutes, were on a builder's own lock. They are not counted as a part. S133 is the
  open task for that watch, and this is its answer.

## The fixes filed

| task | rests on | rule | it works | it broke nothing | it is used |
|---|---|---|---|---|---|
| T07 | the search | `RED_CHARGED_TO_ITS_CAUSE.asked_afresh`, kept | minutes the search waits for the tip's answer: 58.7 in four days, to near 0 | changes taken out though the tip passes: none | tip answers asked beside the search, of all |
| T08 | sorting out | none changed | run's end to suspects: median 29 s, to under 5 (GUESS) | failures whose suspects differ from the old reading's: none | failures read so, of all |

**For the GM, not filed.** Letting unrelated changes pass a change that waits for a repair would have saved most of the gap. It is 1.7% of the time, so
by the spec's line of 5% it is left. It would be worth asking again if such waits pass 5%.

## How it was counted

`python3 -I after_failure.py`, with `--gap` for the table of the gap and `--each` for a line a stretch; its output is `out.txt`. It reads the lane's log, the
event logs and the reflogs of `staging` and `develop`, and changes nothing. Each second goes to the first part that holds it, in this order: to the
run's end, `develop`'s answer, the search, the next batch's run, the runner stopped, the taking out, the repair builder's start, the wait for a repair,
nothing new to test, sorting out, the next snapshot, the promotion. It stops if the parts and the whole differ, and first runs a small made
case whose answer was worked out by hand.

- **The failed test's moment** is the first failed `test` row of the run in 54 cases. In 12 the check was no test: the end of its own
  minutes is taken.
- **The next promotion** is a whole batch moved to `develop`, by the runner or, for 10 stretches, by hand. The good part of a failed batch
  does not end a stretch, or the gap above would lie outside every one; counted that way the median is 22.2 minutes.
- **The spec's 18 minutes** is not this figure's before: it was counted another way. The before for this feature is 23.5.
- **Guesses**: the 5% line is the spec's. Every other number here was read from the logs. The figures of the lines under the table come from the
  smaller scripts beside this file: `next_runs.py`, `rebuilt.py`, `build_share.py`, `log_steps.py` and `tips_and_locks.py`. The size of the event
  logs was read once by hand at 21:23Z.
- **Left out**: what a failure cost after its next promotion, such as builders held by it.
