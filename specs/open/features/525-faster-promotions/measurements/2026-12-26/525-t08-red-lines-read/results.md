# How long a failed promotion takes to read its own red lines (525 T08, 2026-12-26)

Load this file when: you ask why the runner took half a minute after each failed run, or whether the shorter reading may miss a line.

After a failed run the runner reads the event logs for that run's red lines. It read every log whole. It now opens only the logs written
since the run began, and parses only the lines that ended after that.

| what was measured | every log whole | the logs of the run |
|---|---|---|
| read | 1,140 MB in all | 237 MB in 7 logs written in the last 20 minutes |
| time, by turns, loads 35 to 65 | 16.2 to 33.9 s, 5 runs | 0.5 to 3.5 s, the same 5 |
| processor time | 14.1 s | 0.4 to 0.6 s, the 6 newest runs |

`make how-sure MATTERS=5 LESS=1` on the first four pairs: BETTER, by 6 to 40 s. The fifth pair came after.

**The same lines.** For each of the 110 failed runs from 2026-12-21 23:21Z to 2026-12-26 09:54Z both readings gave the same lines in the same
order (`same.txt`, its last line). An older run's figures there are higher than it would have had: most logs have been written since. So that check
tries the reading of the lines, not the leaving out of logs. That rests on a line being written after its step ended, and on tests.

## The steps after the first row, taken apart

`sorting-steps.txt` parts T06's 107.9 minutes of "sorting out" by the two rows each piece lies between.

- **The same reading, again.** The runner read the logs once for the failure, once more before asking `staging`'s tip, and once for each red
  part of a batch. 93 of the 131 pieces hold such a reading. At its median of 29 s that is about 45 minutes (worked out, not timed).
- **Bringing the tree to another commit.** Where a piece holds nothing else (a part passed, then the next part's run) its median is 9 s.
- **Two long waits**, 621 s at check-3728 and 530 of 563 s at check-3923, both before a line owed to the session, with no check running. At
  check-3728 a repair was filed and its builder started. What check-3923 waited on is not known.
- Beside "sorting out" stands T06's "repair builder's start", 27.9 minutes. With the two waits it is 47 minutes: the task filed from this.

## How it was counted

- `python3 -I sorting_steps.py [--each]`, over T06's window and with its parts; it changes nothing.
- `replay.rs.txt` is the program that compared the two readings. It included `red_lines.rs` as it stands in the tree and was built for release.
  Its spans are the `run` rows' ends less their minutes and 2 s. `timed-by-turns.txt` holds the timed pairs, from a first form of it that ran the
  old reading for each span.
- The machine was busy throughout, as it is when promotion runs.
- **Not measured**: the time from a run's end to its `attribute` row with the new reading in use. It is read from the lane's log after 20 failures.
