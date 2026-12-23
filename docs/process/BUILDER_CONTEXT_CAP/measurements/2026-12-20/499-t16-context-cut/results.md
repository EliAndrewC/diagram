# Which cut saves a builder's context most (499 T16), 2026-12-20

The second half of 494 T98: 499 T15 (`../499-t15-builder-context/results.md`) measured what fills a builder's context; this
estimates, on the same transcripts, what each of the three cuts the task line names would save, and names the one that wins.

How got: 499 T15's `measure.py 2026-12-17T00:00:00Z` rebuilt `sessions.jsonl` (2026-12-20, 522 sessions, the same 502 ended before
15:00Z, 97 of them capped, as T15 counted), then `python3 -I estimate.py sessions.jsonl 2026-12-20T15:00:00Z > tables.txt`, which
also reads each session's transcript for every API call's time and context. A cut takes bytes out of the results it reaches; each
later call's context falls by those bytes at 2.07 bytes a token (T15's figure); a capped session is KEPT UNDER the cap when no
call's lowered context passes 300,000. Tokens SPENT fall, for each cut, by its tokens times the calls after it, since each later
call reads it again from the cache. All 502 sessions spent 2,911,807,695 tokens.

## The three cuts

| cut | capped sessions kept under the cap (of 97) | peak cut, capped, median tokens | spent cut, all 502 |
|---|---:|---:|---:|
| (a) a read returns at most 20 kB | 34 | 12,966 | 2.9% |
| (a) at most 12 kB | 90 | 56,134 | 12.3% |
| (a) at most 12 kB, half the cut read back | 71 | 28,067 | 6.2% |
| (a) at most 8 kB, half the cut read back | 90 | 45,142 | 10.3% |
| (a') a WHOLE read (`cat`, a Read with no range) at most 12 kB | 74 | 30,617 | 8.4% |
| (a') a whole read at most 12 kB, half the cut read back | 43 | 15,309 | 4.2% |
| (a') a whole read at most 8 kB | 90 | 50,302 | 13.0% |
| (a') a whole read at most 8 kB, half the cut read back | 67 | 25,151 | 6.5% |
| (b) the rules read at launch half as long | 3 | 5,176 | 3.2% |
| (b) the rules read at launch gone (a bound, not a choice) | 22 | 10,352 | 6.4% |
| (c) every capped task in two halves | 97 | each half peaks at 215,190 | costs 5.5% more |

(a) A SMALLER RETURN FROM A READ caps each shell read (`cat`, `sed -n`, `head`, `tail`, a saved output re-read) and each Read. A
builder that needed what was cut reads part of it again; that share is not in a transcript, so each cap is shown with none and
with half read back. (a') reaches the whole reads alone, the form a guard sees before the read runs: the command names the file,
and its size is known.

(b) FEWER RULES: the builder rules read at launch (`common.md` 19,906 bytes, `fix.md` 3,336) are cut at their first read. Halving
them saves about 5,200 tokens a session, under 2% of the cap, and keeps 3 of the 97 under it; even deleting them all keeps 22.

(c) SMALLER TASKS: each capped task split in two before it is built. Each half opens as a session does (28,033 tokens, T15) and
orients itself as a first session does by its first edit (85,341 tokens at the median, over the 136 first sessions with an
Edit or Write to the tree), then does half the rest. Every half peaks under the cap (median 215,190), but each split adds a
session whose orientation spends 1,645,160 tokens at the median: 5.5% more spent over the 97, where (a) and (b) spend less. And
the split must be chosen before the task is built, while its size is not known: 79 of 403 first sessions capped, 324 did not, and
no figure in a task line told them apart (T15). The restart at the cap is already this split, made when the size is known, and 16
of its 70 met the cap again (T15).

## The winner

(a), a smaller return from a read, in the form (a'): a builder's whole read of a file over a size bar refused before it runs,
the refusal naming the file's size and lines and the ranged read (`grep -n` for the place, then `sed -n '<a>,<b>p'`) that
replaces it. At 8 kB with half the cut read back it keeps 67 of the 97 capped sessions under the cap and spends 6.5% less over
all 502; at 12 kB, 43 and 4.2%. It reaches every session, not only capped ones, and asks no change to how tasks are cut. Filed as
499 T20; its bar is a knob, set from these rows and re-measured after it lands.

## Limits

- The share of a cut a builder reads back is not in the transcripts: none and half bound it. A read cut where the whole was
  needed costs a call; the follow-up's re-measure counts the part reads that follow a refusal.
- A Bash call is classed by its command's words (T15's classing); a `cat` piped to `head` counts as a whole read, so (a')
  overstates a little.
- (c)'s orientation is a first session's to its first Edit or Write; 136 of 403 first sessions made one (others edited through
  the shell, made none, or were not first sessions by the brief's words).
- The 2.07 bytes a token is one session's (T15).
