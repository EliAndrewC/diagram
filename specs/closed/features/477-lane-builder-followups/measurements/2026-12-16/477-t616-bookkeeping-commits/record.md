# 477 T616: do staging's bookkeeping commits cost the promotion anything?

Measured 2026-12-16 ~13:30Z by 477 T616's builder, read-only, over the correctness tier's (promotion's) last 3 days:
`check` snapshots from 2026-12-13T13:27:37Z to 2026-12-16T13:17:28Z (388 distinct snapshot ids).

## The question

At ~13:0xZ staging stood 72 commits ahead of develop for about 12-14 hand-ins: task filings (one commit each), file-staged
sync commits, regenerated `refs.json`, merges. Does that count cost anything - the tier's bisection steps, or promotion minutes -
against hand-ins alone?

## Commands

- `python3 -I count.py 2026-12-13T13:21:00Z` -> `count-3days.txt`: each snapshot's `changes` (the first-parent chain
  `develop`..S, `l7r-lane/lane.jsonl`'s `snapshot` lines) classed as a hand-in (a `done` line of `builder-pool.log` with
  `handed_in` true names the commit), a merge (two parents), a `refs.json` regeneration, a revert, or other (filings, syncs,
  close-out records, fix-up carries); each snapshot's whole-run and prefix-run (`run` lines with `prefix`, the bisection's)
  minutes.
- The two inline `python3 -I -c` readings whose output is `no-hand-in-snapshots.txt` and `bookkeeping-only-snapshots.txt`: the
  unique changes, and the snapshots holding no hand-in, split into those of filings/refs/syncs alone and those holding a merge or
  revert.
- `jq` over `lane.jsonl` for the one long run among them, `check-2840` (below).

## Figures

| figure | value | unit |
|---|---|---|
| distinct snapshots | 388 | snapshots |
| unique changes promoted | 837 | commits |
| of them hand-ins | 223 | commits |
| changes per hand-in (snapshot-weighted) | 1,213 / 320 = 3.79 | commits per hand-in |
| changes by kind (snapshot-weighted) | hand-in 320, merge 516, refs.json 41, revert 107, other 229 | commits |
| whole-snapshot run time | 1,563.0 | minutes |
| bisections | 6 | snapshots |
| bisection prefix runs | 13, 83.4 minutes (6.4 a run) | runs, minutes |
| ceil(log2 changes) summed over the 6 | 24 | runs (the search's bound with every commit) |
| ceil(log2 hand-ins) summed over the 6 | 15 | runs (the bound were the chain hand-ins alone) |
| snapshots holding no hand-in | 208, 291.9 minutes, median 0.3 | snapshots, minutes |
| of them filings/refs/syncs alone | 25, 57.7 minutes, median 0.30 | snapshots, minutes |
| of those, check-2840 | 45.9 | minutes - a fix-up's carry (`lane-end: batch lane-529's fix-up r557 ... carried onto staging`), code, not bookkeeping |
| so filings/refs/syncs alone, net | 24, 11.8 | snapshots, minutes |
| of them holding a merge or revert, no hand-in | 183, 234.2 | snapshots, minutes |

Whole-run minutes by the snapshot's change count (median): 1 change 1.7 (211 snapshots), 2-3 changes 0.2 (118), 4-7 changes
3.6 (35), 8-15 changes 9.2 (9), 16+ changes 7.7 (15) - not monotone in the count: a run's time follows the crates its changes
touch, and a filing touches `specs/` alone.

The six bisections (changes, hand-ins, prefix runs, ceil(log2 changes), ceil(log2 hand-ins), prefix minutes):
check-2690 5, 4, 3, 3, 2, 33.4; check-2825 2, 2, 1, 1, 1, 1.8; check-2897 5, 2, 3, 3, 1, 6.2; check-2898 18, 6, 1, 5, 3,
14.0; check-2899 42, 9, 2, 6, 4, 4.5; check-2900 49, 10, 3, 6, 4, 23.5.

## Reading

- BISECTION: the count's ceiling is 9 runs over 3 days (24 - 15), but the searches ran 13, at or under the hand-ins-alone bound
  in 4 of 6 (above it in check-2690, check-2897: 1 and 2 runs), as a green prefix moves `develop` and the red is often placed
  from the record before any prefix. At 6.4 minutes a prefix run, the count's measured cost is 3 runs, ~19 minutes in 3 days,
  and its worst case 9 runs, ~58 minutes.
- PROMOTION MINUTES: snapshots of filings, `refs.json` and syncs alone took 11.8 minutes of the tier's 1,563 in 3 days (0.8%),
  median 0.3 minutes - each one a hand-in arriving meanwhile waits for. The 183 no-hand-in snapshots holding a merge or revert
  (234.2 minutes) are take-main merges and ejections' reverts, carrying code; neither lever of the task line touches them.
- So the count costs little: folding filings into the session's next commit and file-staged's syncs into one per filing would
  save at most ~12 minutes of check time and 3 to 9 prefix runs (~19 to ~58 minutes, only on a red) in 3 days. No lever is
  filed; the task line's "where it does" does not hold.
