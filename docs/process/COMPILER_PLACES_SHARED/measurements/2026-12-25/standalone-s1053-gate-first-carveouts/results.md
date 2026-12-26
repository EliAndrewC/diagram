# What still goes ahead of a builder's gate build, and what it costs (standalone S1053, 2026-12-25)

499 T57 lets a builder tree's `l7r-gate` build take a compiler place before other long builds. Two kinds still go ahead of it: a short
build taking its first place, and a build on the critical path (promotion's checks, the landing). The ruling that let T57 land
(`specs/open/standalone-tasks/arbiter.jsonl`, 2026-12-21) asked what each costs a gate build. 499 T72 read the rest of the trial
(`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-25/499-t72-gate-first-day/results.md`) and not this.

## The answer

**Neither holds a gate build back, so neither is narrowed and the rule stands as it is.** On the trial's day the gate builds waited
730 s in all. At most 4 s of that was behind a short build, and at most 80 s behind a critical one.

| | the day before | the trial's day | since the tools were kept |
|---|---|---|---|
| window (UTC) | 12-20, 02:09 to 15:21 | 12-21, 02:03 to 15:21 | 12-24 02:43 to 12-25 13:20 |
| gate builds, and how many waited | 139, 135 | 54, 41 | 36, 30 |
| their wait for a place (the build waits on it) | 18,194 s | 730 s | 2,972 s |
| of it, with a short build waiting for its first place | 2,595 s, 14% | 4 s, 1% | 0 s |
| of it, with a critical build waiting for its first place | 4,572 s, 25% | 80 s, 11% | 125 s, 4% |
| of it, with another long build waiting | 16,407 s, 90% | 463 s, 63% | 2,563 s, 86% |
| other builds compiling beside one, mean | 3.0 | 2.0 | 3.9 |
| of them, critical | 0.7, 24% | 0.5, 27% | 0.9, 23% |

The rows of waits overlap, since several builds can wait at once, and are not to be added. Each is the most that kind can have cost: a
gate build may have waited in those seconds because every place was taken. The rows of builds beside one run alongside the gate build.

- **Short builds**: one of the 41 waits met one, for 4 s.
- **Critical builds waiting**: 14 of the 41 waits met one, the longest for 18 s. Since then, one of 30 did, for 125 s.
- **Critical builds compiling**: about a quarter of the crowding, on all three days. Long builds of other trees are the most of it, 57
  to 69%. The 27 gate builds of the trial's day with the larger critical share took a median 82 s, the other 27 took 72 s: too few, and
  too unlike in what they built, to call a difference.

## What it does not show

- How many places a gate build went without because a critical build grew first. The log has the most places lent to a build, on 7 of the
  54 alone, and no count of the looks that found none.
- Builds of no known kind are 4% of the trial day's compiling, 8% of the day before's and 3% since. If all were critical, the trial
  day's share would be 32%.

## How it was measured

- **Builds and waits.** Every `tool-build` line of `l7r-gate` from a tree `b<n>`, none sampled. Everything beside them is every compile
  of any tree of the repository: 499 T72 counted builder trees alone, and a build's own wait as compiling, so its "2.4 others" is not
  this 2.0.
- **Kind.** The place the build's hold line names (`~/.cache/l7r-build-slots/holds*.jsonl`): a short place is short, the critical place
  or a `check-tier` or `land` run in any place is critical, and any other is long. A run that keeps its place between builds writes one
  line, so a build with none takes its run's last, up to half an hour old.
- **Check on it.** The builds, their 9,241 s of cargo and their 730 s of waits are 499 T72's own figures.
- **To run it again**: 499 T72's `scan.py`, then `python3 carveouts.py <folder of the holds logs>`, about two minutes. The output is
  `output.txt`. The holds logs roll over at about 4 MB: the copy read is 499 T72's, taken 2026-12-25T13:24Z, in `/tmp/499-t72-logs`.
