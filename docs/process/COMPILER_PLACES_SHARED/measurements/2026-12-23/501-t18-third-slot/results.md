# A third wide build slot (501 T18, 2026-12-23)

Load this file when: you think builders wait for a build slot, or you are about to change the count of compiler tokens.

**The answer.** There is no third slot to add. Since 494 T22 (2026-12-20) sixteen builds may hold a place at once, and a build waits only for one of
the machine's eight compiler tokens. More tokens go with shorter waits only while 7.5 or more trees are held, and there the containers' memory has
little room left. The count stays at eight.

Method: `read.py` (its output is `out.txt`), over the `slot-wait` lines of the pool trees and the memory sampler's lines, 2026-12-18 to
2026-12-23T21:00Z. It gives 71.7 h of waits in `make builder-checks` before 501 T06's cut; T06's own reader gave 71.0.

## The wait after 501 T06's cut

T06's commit is of 2026-12-21T16:46Z; the hour after it is left out.

| window | trees held | wait, min a tree-hour | median, 90th, longest wait | share of builder-checks' phase time |
|---|---|---|---|---|
| before, from 12-18 | 5.2 | 16.1 | 10 s, 102 s, 1,703 s | 29% |
| the part of it with no places, from 12-20T07:06Z | 5.5 | 8.3 | 11 s, 99 s, 1,047 s | 21% |
| after | 8.4 | 16.2 | 28 s, 331 s, 5,540 s | 22% |
| 12-23 alone | 8.8 | 18.1 | 78 s, 605 s, 4,167 s | 30% |

The wait a tree-hour is no lower after the cut. More trees were held after it, so this does not say what the cut itself saved.

## More tokens, from the hours that had them

On 2026-12-21 the count was raised to 12 for builders started from 14:45Z (499's `request.md`). An hour counts here as one with more tokens where a
tenth of its samples showed 10 or more rustc. Caps of 10 GiB or less:

| trees held | hours | wait, min a tree-hour, median hour | samples with under 0.7 GiB of room |
|---|---|---|---|
| under 7.5, 10 or more rustc | 9 | 5.3 | 0.0% |
| under 7.5, fewer | 37 | 6.7 | 0.6% |
| 7.5 or more, 10 or more rustc | 9 | 5.5 | 6.9% |
| 7.5 or more, fewer | 9 | 11.3 | 4.6% |

0.7 GiB is the room left where memguard kills (about 9.3 of 10 GiB). Room is counted over every container, under the cap in force at the sample.

Two more tokens laid on the samples that already had 7 or more rustc: the share under 0.7 GiB of room goes from 2.4% to 6.3% at 0.235 GiB a rustc
(477 T621's fit), and to 44.1% at 1.42 GiB, the most a build of one crate took.

## What a tree takes (501 T12's figures)

331 holders since 2026-12-22T00:45Z. Peak, 10th, 50th, 90th and 99th percentile: 0.21, 0.37, 2.06 and 3.52 GiB. Mean over a holder's time: 0.09, 0.12,
0.29 and 0.50. Of the 409 samples under 0.7 GiB of room, 235 had 10 or more trees held.

## What it does not show

- The hours were not assigned at random: what was being built differs between the rows, and nine hours a row is few.
- An hour's rustc count is the sign of its tokens, not a record of the setting; a rustc outside the pool counts too.
- Whether memguard killed anything in these hours: its log is not in this container.
- A builder that runs inside the coordinating session has only its builds counted in its tree's memory.
