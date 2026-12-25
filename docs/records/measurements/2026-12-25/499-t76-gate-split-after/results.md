# What splitting l7r-gate into one program per area saved, once it was built (499 T76, 2026-12-25)

499 T38 cut `l7r-gate` into seven programs, one per area. 499 T31 had estimated what that would save: 2,060 to 3,726 s of the 10,380 s
the gate's builds took on 2026-12-20, 12:16Z to 21:27Z. This asks what it did save.

## The answer

**The split halved the builders' gate build time while they used it: 46,800 s saved on its first full day (53%) and 88,200 s on its
second (48%).** This is modeled: the same edits, replayed as builds of one whole gate at the same day's speed. T31's estimate, taken over
the builders' builds it could trace, was 46%.

The raw totals still went up, because far more was built on a slower machine:

| builders' trees | T31's window (9.2 h) | day 1 (24 h, 3 of them halted) | day 2 (24 h) |
|---|---|---|---|
| builds | 68 | 296 | 336 |
| builds an hour | 7.4 | 12.3 (14.1 without the halt) | 14.0 |
| seconds | 12,934 | 45,375 | 96,020 |
| median seconds a build | 159 | 86 | 127 |
| tasks that built | 25 | 55 | 39 |
| builds a task | 2.7 | 5.4 | 8.6 |
| mean seconds a task | 517 | 825 | 2,462 |

T31 counted 44 builder builds and 8,310 s in its window, joining the store's asks to the slot log. This record reads the event logs' build
lines, which hold 68. The table compares like with like, so T31's 10,380 s is not set beside the later days' figures.

**The builders' saving has since ended.** Since commit f61079d451 (2026-12-24T02:43Z) a builder's tree runs a kept tool. In the 24 h after
it, the builders' trees built the gate 10 times (3,508 s), each time the whole one. The split still serves the trees worked by hand: 26
builds in those 24 h, 3,400 s saved (31%).

## Method

- **The days.** T38's repair (ab7c7a5fbf) reached develop at 2026-12-21T13:35:47Z, by develop's reflog. Day 1 is the 24 h from there, day 2
  the next 24 h. The builders' trees had run the split from `staging` since about 02:00Z on the 21st.
- **A build's seconds.** The `tool-build` Phase lines of the event logs, start to end. A Phase line starts with its slot, so the
  wait for the slot is outside it (day 1: 298 of 298 lines start within 1.4 s of their Hold line).
- **Served and built.** The outcome column of the tool store's `asks.log`.
- **As one whole gate** (`whole.py`). Each Phase line names the crates cargo recompiled. A recompiled crate counts as edited unless a
  crate it builds on was recompiled with it, or since its own last compile in that tree. One whole gate would have
  recompiled every edited crate and every gate crate built on it, then linked once. A build that holds no edited crate, as `rest` right
  after `checks` on the same edit, it would not have needed.
- **Lines to seconds.** The day's own seconds for 1,000 recompiled lines (1.85 on day 1, 2.94 on day 2), so the machine's load is on
  both sides. Links are taken at 6 s for the whole gate, as in T31. At 3 s to 24 s the share saved stays 52-53% and 47-48%.
- **Left out.** Two builds of day 1, 11,088 s and 11,068 s long: nothing on the machine took a slot from 09:00Z to 12:01Z on the
  22nd. The replay also leaves out the 19 and 5 builds that failed or do not name their crates (3,918 s and 2,447 s).

Run: `python3 after.py <git common dir>/l7r-events` (`totals.txt`), and `whole.py` with that directory, three copies of `rust/`
(develop at 3186e49adb, 4b0ba89364 and c5d8cc7c37) and an output file (`whole.txt`). `rows.tsv` has a line a build.

## Each program, in the builders' trees

| program | day 1: built, seconds | served | day 2: built, seconds | served |
|---|---|---|---|---|
| checks | 144, 26,131 | 98 | 165, 57,812 | 44 |
| rest | 115, 15,442 | 85 | 131, 29,018 | 38 |
| reviews | 22, 233 | 0 | 16, 340 | 0 |
| task | 5, 255 | 0 | 7, 754 | 0 |
| measure | 5, 1,657 | 0 | 1, 7 | 0 |
| lane | 2, 159 | 0 | 2, 2,036 | 0 |
| land | 1, 47 | 0 | 7, 1,063 | 0 |
| the whole gate | 2, 1,451 | 1 | 7, 4,990 | 0 |

## Where the saving came from

| | day 1 | day 2 |
|---|---|---|
| lines recompiled, as built | 22.2M | 32.3M |
| lines one whole gate would have recompiled | 47.3M | 62.3M |
| builds, as built | 281 | 336 |
| builds of one whole gate | 195 | 213 |
| seconds, as built | 42,046 | 96,020 |
| seconds, one whole gate (modeled) | 88,819 | 184,263 |

- The split makes more builds, each much smaller. About a third are a second program built for an edit already built into another
  (86 and 123, taking 10,169 s and 21,990 s).
- `checks` and `rest` are about 95% of the area programs' seconds on both days. The other five hardly ran in a builder's tree.
- The shared copies of develop and staging were never split. Their `l7r-gate` builds took a median 78 s in T31's window and on day 1, and
  201 s on day 2, which shows how much slower the machine was that day.

## The extra lane-step calls

The task and land programs hold no lane code, so they ask the lane's program for its steps through the launcher.

- **One call takes about 0.13 s**: median 134 ms, 90th percentile 199 ms, over 25 calls at a load of about 55. The lane program alone takes 38 ms of
  it. Timed on a step name that does not exist, so it holds the start, the input read and the answer, and none of the step's own work,
  which one whole gate does too.
- **A hand-in onto `staging` makes two**, not one: `on-hand-in` and `check-tier`. That is about 0.3 s a hand-in, and at most 28 s and 40 s
  for the 104 and 148 hand-ins of the two days. The hand-in waits on it.
- **No hand-in makes them now.** Since 2419607e48 (2026-12-23T18:10Z) a hand-in runs develop's shared build, the whole gate, which
  answers its lane steps itself.

## Limits

- The whole gate's seconds are modeled from line counts, not measured. As a check, the 7 whole gates builders did build on day 2 took
  2.69 s for 1,000 lines, against 2.94 for all that day's builds.
- An edit to a crate that the program asked for does not hold is not seen, though a whole gate would have recompiled it. This makes the
  saving look smaller than it was.
- The replay keeps the builders' asks as they were. With one whole gate, slower builds might have been asked for less often.
- A make waits on the gate build it asks for. How much of these seconds held a builder up was not measured.
- No count of hand-ins says which ones ran a land program and which a whole gate, so the lane-step totals are upper bounds.
