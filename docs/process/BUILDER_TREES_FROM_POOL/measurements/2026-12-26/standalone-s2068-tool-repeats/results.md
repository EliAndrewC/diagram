# Tools compiled again in builders' trees: 36 of the 39 minutes were no repeats (S2068)

2026-12-26. **Answer**: the builds were right and the count was wrong. S1749's `again.py` kept a tree's tool builds and its checks as two
histories, but both compile into the tree's one target directory. So a check that had compiled an edited crate was unseen, and the tool built
on it next read as a repeat.

The same day as S1749's: 2026-12-25T23:01Z to 2026-12-26T23:01Z, 319 crates and 39.4 minutes in 59 tool builds.

| what the tree's other builds had compiled below the crate since the tool's last build | crates | minutes |
|---|---|---|
| a crate at another text: an edit, so the tool had to be built | 279 | 36.1 |
| a crate at the same text | 34 | 2.7 |
| nothing that a line shows | 6 | 0.6 |

- **An example**: b5, `l7r-guard` at 04:30:21Z. Cargo named `l7r_lane`, and the tools' lines showed no build of it. `make builder-checks` had
  compiled it at 04:24:45Z, for an edit of `quiet_job.rs`, under the same unit hash.
- **The three guesses of the task line**: another target directory, no (`l7r-guard.sh`'s `TARGET` is the tree's, and the hashes are the same);
  a red build between, not needed for any of the 36 minutes; the kept store swapping files, not needed either.
- **The 3.3 minutes left** are four builds, all in b14. In two of them (15:19Z, 16:14Z) the crate below had been compiled for a file with a newer
  time and the same text, S1749's mended cause; the other two (05:50Z, 16:38Z) were not followed further.

## What the mended count shows

`again.py` now keeps one history a tree. It finds 315 minutes of repeats that day, not 286, and the difference is not small in kind:
**43 minutes were tools compiled again for a file's newer time**, against 1 before, since a check had compiled the same text shortly before. Of
these, 41 came after 08:17Z, when S1880 landed, and 32 were the guard's. That is the fault S1749 mended, which so cost about 41 minutes more than
its results say. Its `looks` trigger now holds the mended script's figures: 63 minutes in builders' checks and 43 in tools.

## How it was got

`split.py` on the first `again.py`'s output (commit fbbfb1f9f8), then the mended `again.py`; both prints are `output.txt`. A build's minutes
are shared over its crates by their own seconds, an apportionment.

**Not sure**: a crate's text is read as its build ends, so an edit made meanwhile is laid to the wrong build. That the 41 minutes are all
S1880's is read from their hour and cause, not followed file by file.
