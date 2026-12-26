# How sure past comparisons were (S1861, 2026-12-26)

Load this file when: you judge a setting's trial, plan the length of one, or measure `make how-sure` again.

Got by `bash runs.sh` beside this file, from the tree's root. The hand-ins are the `done` lines of `/diagram/.git/builder-pool.log` in each
period; one is compiled where its commit changes a `.rs` or Cargo file. Each comparison's known scatter is the week before its first period.
What would matter was set at 2 hand-ins an hour (a GUESS), and at 10% for the seconds.

| decision | before | after | the difference may be | word | what the command keeps |
|---|---|---|---|---|---|
| 8 against 12 builders, 12-25 (2.0 and 1.9 h) | 18.5 an hour (37) | 18.8 (35) | -9.7 to +10.2 | CANNOT TELL | 12 |
| 6 against 8 builders, 12-21 (4.4 h each) | 6.8 (30) | 6.6 (29) | -4.3 to +3.9 | CANNOT TELL | 8 |
| 5 against 6 builders, 12-17 (3.0 h each) | 3.6 (11) | 3.9 (12) | -3.6 to +4.2 | CANNOT TELL | 6 |
| 8 against 9 builders, 12-22 (8.8 h each) | 4.5 (40) | 6.3 (55) | -1.7 to +5.3 | CANNOT TELL | 9 |
| 8 against 10 compiler places, 12-23 (3.8 h each) | 8.6 (33) | 11.0 (42) | -3.8 to +8.7 | CANNOT TELL | 10 |
| Rust 1.87 against 1.100.1, seconds to build after an edit, 12-16 (two edits, once each) | 16.8 | 15.6 | too few to say | CANNOT TELL | - |

## What was decided, and what this changes

- **8 against 12**: called no better than 8. The count was kept at 12 all the same, which is what the word asks.
- **6 against 8**: set back to 6 that afternoon "for +8% hand-ins", with promotion's checks at 64 to 88 minutes against 27. The hand-ins could
  not say 8%, or anything. The checks' minutes were what decided, and are not read again here.
- **5 against 6**: six was kept on memory. The hand-ins could not have told.
- **8 against 9**: set back that night over memory. The hand-ins leaned towards nine without showing it.
- **8 against 10 places**: `builders` moved three times inside the after side (7, 8, 9), so it is no trial of the places at all.
- **The compiler**: "within noise" was said of one build of each kind. It should have been "cannot tell". The other reason stands by itself:
  1,308 new lint errors.

No count is changed by this: each has been set since, on other grounds.

## How long a trial must run

From the week to 2026-12-26T05:35Z, 10.0 hand-ins an hour on average. The smallest difference one run of each length can show:

| hours a side | hand-ins an hour | minutes of a compiled task (middle 36.8) |
|---|---|---|
| 1 | 10.8 | 189 |
| 2 | 10.0 | 144 |
| 4 | 11.9 | 191 |
| 8 | 11.9 | 49 |
| 12 | 9.1 | 52 |
| 24 | 9.2 | 79 |

A longer single run hardly helps: the pool's days differ as much as its hours. Two an hour is seen by turns alone, about 26 turns of two hours
a side. The week holds hours when the lane stood still and nights with other settings; `SCATTER=<from>..<to>` names steadier ones.

## Checked against another count

The first row's hand-ins, rates, compiled hand-ins (34 and 26) and middle minutes (19.2 and 43.0) are those of
`/diagram/.git/l7r-reports/builders-12-after.md`, which other scripts counted. The rate after is 18.75, shown as 18.8, so the difference is
0.25. A range is held to the textbook one for a plain case by a test (`how_sure/tests.rs`).

## Where it is weak

- Drawing four blocks again is a rough thing, though widened for it. The known scatter was the wider of the two in the first
  three rows; in the next two the blocks set one end or both.
- A log holds hand-ins, not their size. The command prints the compiled share and middle minutes; whether the work was alike is for the reader.
- Two hand-ins of one task count as two.
