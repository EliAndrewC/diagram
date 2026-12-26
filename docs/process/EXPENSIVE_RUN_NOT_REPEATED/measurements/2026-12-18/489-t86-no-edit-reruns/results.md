# 489 T86: why the 28 no-edit reruns were run again

Method: the 28 pairs the coordinating session's builder-cycles reading of 2026-12-18 classed "after green, no edit" (2026-12-17T21:00Z
to 12-18T15:16Z, 13,179 s for the second runs), each read in its transcript: both commands, the first run's output and the builder's
words between them (`pairs.py`, over that reading's saved classes). Then every builder transcript of the seven days to 2026-12-18T20:40Z
(`week.py`): 643 builders, 2,636 runs of a slow make, the same make words twice with no write seen between. Nothing was run again.

## The 28 pairs

| cause | pairs | their numbers in `pairs.py`'s order | second runs, s |
|---|---|---|---|
| a filtered run, then the full checks: other work | 13 | 1, 3, 6, 8, 9, 10, 12, 15, 16, 18, 19, 20, 26 | 6,842 |
| the first run killed (the harness's 10-minute limit, or the builder's own `timeout`) | 6 | 4, 11, 14, 17, 22, 27 | 4,087 |
| an edit between, which the reading missed (a script's write, `make process-refs`, a kill to mend the code) | 4 | 7, 13, 23, 28 | 1,485 |
| another crate or other filter words | 3 | 5, 21, 24 | 353 |
| **a second look at output the first command's pipe dropped** | 2 | 2, 25 | 412 |

The GM's guess (a second `grep` over output not kept) is right for 2 of the 28, 3% of the seconds. Pair 25 is the plain case: 489 T05's
builder, 2026-12-18 00:31Z, wrote "The filter hid the red. Rerunning unfiltered." of a `make builder-checks` piped through `grep`, and
ran the same red check twice more (431 s, then 408 s) before it saw the red.

## The week

The same words with no write seen between: 126 reruns. 23 followed a run killed by a `timeout` or a signal, and 53 one the harness had
moved to the background, 27 of them then cut by the builders' own words (the harness's limit, or their own `timeout`). 19 followed a finished run read only through
a pipe, 224 s in all, most a filtered `make rust-test` of 1 to 20 s; 31 a finished run whose output was in a log, 5,965 s, some after a
write the reading does not see. A second run moved to the background is counted to its move or its notice, so these seconds are a floor.

## What it earns

- The kept output and the replay: a finished run, the same words, the same code (`scripts/gates/last-run.sh`, `last_run_hooks.rs`).
- No replay after a killed run, the larger cause: it has no finished output, and what it left undone is work. The harness's limit on a
  run moved to the background is a task of its own, 489 T97.
