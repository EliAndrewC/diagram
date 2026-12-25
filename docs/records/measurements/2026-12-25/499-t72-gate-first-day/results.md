# A builder's gate build first: the trial's day (499 T72, 2026-12-25)

499 T57 let a builder tree's `l7r-gate` build take a compiler place before the other builds, on trial from 2026-12-21T02:03:12Z. Did
those builds get faster, what did the others lose, and should the rule stay?

## The answer

**Keep it.** The gate builds almost stopped waiting for a place, and nothing beside them was measurably slower. The back-out
(`~/.cache/l7r-build-slots/gate-first`) stays unset.

| builder-tree `l7r-gate` builds | builds | cargo s | mean | median | mean wait for a place | median wait |
|---|---|---|---|---|---|---|
| 2026-12-20, 02:03 to 15:21Z | 139 | 33,523 | 241 | 189 | 131 s | 54 s |
| the trial, 2026-12-21, 02:03 to 15:21Z | 54 | 9,241 | 171 | 80 | 14 s | 6 s |

The two rows are the same hours at like load: a median load of 28 and 31, and 6 builder trees held in both. The last such build of the
trial's day began at 15:10Z, so the second row is the whole day's.

- **Against the figure to beat**: 171 s a build, under the 213 of 499 T50 (44,208 s over 208 builds).
- **Tokens**: T50's "held at a look" was a live census and has no counterpart in the log. T55's field gives the most lent at once past
  the first: a mean 3.9, on the 7 of the 54 builds that carry it. The other tools' builds in those hours had 1.3 to 3.0. Too few to rest on.

## What the others lost

- **Passed in line.** A gate build passed 9 builds that had come earlier. They waited 178 s more after it started, in all: the most the
  rule can have cost them there. The day before, with no rule, 63 such passings left 8,149 s.
- **Running beside one.** Builds that ran half or more of their time beside a gate build took 0.98 times as long as those beside another
  tool's build, 90% range 0.81 to 1.20. That covers tests, lint fixes, pre-warms and the other tools, each set against its own usual time.
- **By kind, the same hours.** Mean seconds: test builds 58 before, 19 in the trial; lint fixes 94 and 52; pre-warms 28 and 33. Mean wait
  outside the tool builds: 37 s and 31 s. These moved with the day's work and prove nothing alone.
- **The gain** is about 2,200 s set against the area programs' builds of the same hours, which the rule does not cover (mean wait 54 s),
  or 6,300 s set against the day before.

## What it does not show

- **The faster cargo is not all the rule's.** The gate builds had fewer compiles beside them, a median 2.4 against 4.5, and many edits
  were smaller. The wait is the cleaner measure.
- **Not every build was under it.** 42 of the 54 ran in trees that held T57, 7 in trees that did not yet, and 5 could not be told.
- **The rule soon covered little.** 499 T38 split the gate into area programs at 05:57Z on the trial's day. The rule names `l7r-gate`
  alone, so from then to 2026-12-24T02:43Z 757 area builds went in line as any other and 42 whole ones went first.
- **Since then it covers nearly all again.** A builder's tree runs kept tools from 2026-12-24T02:43Z (`f61079d451`), and what it still
  builds is the whole gate: 36 builds against 1 area build in 34.6 hours. So the rule's name needs no change.
- **Under today's load it is near an even trade.** In those 34.6 hours, at a median load of 53, the 30 gate builds that waited did so for a
  mean 99 s, against 271 for other builders' long builds: about 5,200 s gained. The 23 earlier-come builds passed waited 4,796 s more, at
  most. Some of those were passed for other reasons, such as a prioritized task's build.

## How it was measured

- **Builds.** Every `tool-build` line of `.git/l7r-events/*.jsonl` from a tree `b<n>`, all of them read, none sampled. Times are UTC.
  The whole of 2026-12-20 gives 218 builds here against T50's 208, which read the day before it ended.
- **Waits.** The same tree's `slot-wait` line ending within 5 s of the build's start; no line counts as no wait.
- **Passed.** A wait that began before the gate build's and was still going when that build started. It counts critical and short
  builds, which the rule does not pass.
- **Usual time.** The median of the green builds of the same step and crates in the window, four or more, each of 2 s or longer.
- **Covered.** Whether the tree's HEAD at the build, from its reflog, holds T57's commit.
- **To run it again**: `scan.py` first (it writes `/tmp/499-t72-logs/rows.json`), then `windows.py`, `passed.py` and `covered.py`. Their
  output is `output.txt`. The logs grow, so the last window ends at 2026-12-25T13:20Z.
