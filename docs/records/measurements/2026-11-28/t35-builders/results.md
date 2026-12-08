# The number of builders: three, four or five (461 T35)

Read 2026-11-28, 20:05Z to 20:20Z, from what was already recorded; nothing was built and no source changed. The GM's question of
the night: with the landing lane no longer the limit (461 T101 landed 19:27Z), would a fifth builder mean more landings, and does
the machine carry it?

**The short answer.** The record cannot say whether a fifth builder adds hand-ins: the hours that could show it are 0.6 at four
trees and 0.2 at five since T101, and before T101 the coordinator was the limit. The machine's memory carries a fifth on the
typical sample and does not carry the rare worst one - at four trees either - because a rust-analyzer the session's LSP plugin
started at 14:11Z holds 3.0 GiB of the container's 10. A fifth tree (`diagram-backlog-b2`) was made at 20:06:40Z, while this
was being measured, so the trial is running: read it after eight warm hours (FR-010's like window) against the thresholds in section 7.

## 0. How it was read

- `T35_UNTIL=2026-11-28T20:19:10Z python3 dev/measurements/2026-11-28/t35-builders/t35-analyze.py > tables.txt` - every table
  below; `T35_UNTIL` freezes the window so the tables print again as they were read. `tables-boundary-15z.txt` is the same with
  `T35_BOUNDARY=2026-11-28T15:00:00Z` (see the boundary, below).
- `python3 dev/measurements/2026-11-28/t35-builders/t35-lane.py > lane.txt` - the lane's queue wait (section 3b).
- `python3 dev/measurements/2026-11-28/t35-builders/t35-episodes.py > episodes.txt` - what ran at each maximum.
- Sources, all under `/diagram/.clones/diagram-backlog/.git`: the sampler (`l7r-events/samples/mem-samples.1.jsonl` and
  `mem-samples.jsonl`, 15,937 samples of 10 s, 2026-11-26T20:52Z to 2026-11-28T20:19Z, seven gaps of 5 to 101 minutes); the pool's
  log (`builder-pool.log`: 329 holdings of a tree, each with its brief's kind where the log has one); the `Phase` lines of
  `l7r-events/*.jsonl` (102,065, NUL bytes dropped).
- Units: GiB is 2^30 bytes. The cap is `memory.max`, 10.00 GiB (10.74 GB; it read 12 GiB for 18 samples at 17:16Z-17:20Z);
  `memory.swap.max` is 0. Memory is ANONYMOUS memory (`anon`): `memory.current` sits at the cap on file cache at every count and
  says nothing. "Within 1 GiB of the cap" is anon over 9.0 GiB.
- "Trees held" is the sampler's `held` less the lane's tree; it agrees with the pool log's take and release at 15,847 of 15,937
  samples. A held tree is not a builder at work: its builder may be thinking, waiting, finished and not yet released (before 461
  T43 the session ran the hand-in after the report), or a measurement that compiles nothing. Every row is "at most that many".
- **Three and four are not run windows.** The count floats as tasks end: most time at three is a four-tree pool between a
  release and the next handout, plus the stretches the session ran three (2026-11-26 22Z, 2026-11-27 11Z-13Z and 20Z).

### What was going on (the regimes; FR-010)

| regime | from - to (UTC) | hours sampled | caches | the rust-analyzer | who integrated |
|---|---|---|---|---|---|
| A | 11-26 20:52 - 11-28 09:53 | 36.2 (of 37.0 wall hours; the sampler's gaps are the rest) | warm | none (floor 0.8 GiB) | the coordinator for the first 29 of its 37 wall hours; the lane from its first batch, 11-28 02:07Z (37 lane lines of the pool's log fall in A, 02:07Z to 06:42Z) |
| A2 | 11-28 11:34 - 13:14 | 1.7 | warm | none | the lane |
| B | 11-28 13:44 - 16:00 | 2.3 | COLD (container rebuilt about 13:00Z) | from 14:11Z, 1.4 to 2.8 GiB | the lane |
| C | 11-28 16:00 - 20:19 | 4.1 | warm again | 2.8 to 3.2 GiB | the lane; T101 (a batch is every waiting hand-in) from 19:27Z |

**The cold/warm boundary is a judgment; the logs do not give one.** A builder tree's test-build step (`builder-checks` `build`) has
a median of 4.2 s in A (n 1,229, 90th 22.7). By hour on the 28th its 90th percentile is 73.5 s at 14Z, 34.5 at 15Z, 84.4 at 16Z,
37.3 at 17Z, 26.3 at 18Z and 63.9 at 19Z: 14Z is cold on any reading (a lint step of 406 s), 15Z looks warmer than 16Z, and no hour
comes back to A's 22.7. The tables put the boundary at 16:00Z. Read again at 15:00Z (`tables-boundary-15z.txt`) no row this record
relies on changes its reading: C at three trees is 3.75 / 5.00 / 7.61 GiB over 1.4 h (4.00 / 5.17 / 7.61 over 0.9 h at 16:00Z), at
four 3.83 / 5.06 / 7.02 over 3.0 h (3.95 / 5.15 / 7.02 over 2.7 h); slot waits 0.58 and 2.00 minutes a tree-hour (0.19 and 1.98).

## 1. Memory and load by trees held

Anonymous memory, GiB, median / 90th percentile / maximum; load1 on 22 cores; rustc processes; all per 10 s sample.

| regime | trees | hours | anon median / 90th / max | within 1 GiB of cap | over 7 GiB | load1 median / 90th / max | rustc median / 90th / max | memory stall (full), s an hour | CPU stall, s a sample (median) | gate running |
|---|---|---|---|---|---|---|---|---|---|---|
| A warm | 2 | 3.3 | 1.27 / 2.37 / 5.52 | 0 | 0 | 10.6 / 25.0 / 54.3 | 1 / 6 / 32 | 19 | 0.2 | 35% |
| A warm | 3 | 11.6 | 1.14 / 2.23 / 5.91 | 0 | 0 | 10.2 / 25.0 / 606.9 | 1 / 4 / 31 | 22 | 0.2 | 22% |
| A warm | 4 | 14.2 | 1.36 / 2.70 / 8.43 | 0 | 5 | 16.8 / 37.1 / 340.9 | 1 / 10 / 49 | 29 | 0.4 | 26% |
| B cold | 3 | 0.9 | 3.63 / 5.64 / 7.20 | 0 | 2 | 22.9 / 50.0 / 70.9 | 2 / 15 / 28 | 8 | 1.4 | 71% |
| B cold | 4 | 1.1 | 3.62 / 6.77 / 8.97 | 0 | 33 | 29.5 / 88.0 / 105.0 | 5 / 32 / 60 | 8 | 2.6 | 74% |
| C warm | 2 | 0.4 | 3.70 / 5.14 / 6.69 | 0 | 0 | 21.7 / 46.6 / 55.6 | 2 / 16 / 26 | 73 | 0.4 | 66% |
| C warm | 3 | 0.9 | 4.00 / 5.17 / 7.61 | 0 | 3 | 23.2 / 44.7 / 90.1 | 2 / 12 / 23 | 92 | 0.7 | 61% |
| C warm | 4 | 2.7 | 3.95 / 5.15 / 7.02 | 0 | 1 | 24.8 / 45.4 / 186.2 | 2 / 11 / 31 | 55 | 0.7 | 49% |
| C, five live | 5 | 0.2 | 4.74 / 6.63 / 7.18 | 0 | 3 | 28.0 / 43.9 / 48.5 | 4 / 16 / 35 | 24 | 1.6 | 24% |

- **No OOM kill** in any sample, at any count. **No sample within 1 GiB of the cap**, at any count: the closest is 8.97 GiB,
  1.03 GiB under it (14:06Z, regime B).
- **Three to four trees moves the typical sample by little and in no fixed direction.** Median +0.22 GiB in A, -0.05 in C; 90th
  percentile +0.47 in A, -0.02 in C. The regime moves it far more: C sits 2.6 to 2.9 GiB above A at every count, which is the
  rust-analyzer (section 2).
- **The tail is the builds', not the trees'.** At a fixed number of rustc processes the count of trees does not matter (A,
  5-12 rustc: median 2.19 GiB at two trees, 2.06 at three, 2.21 at four; 13-24 rustc: 2.87, 3.12, 3.36). All 40 highest
  samples fall in five episodes, and three episodes hold 36 of them:
  - 03:59Z on the 28th (5 samples, max 8.43 GiB, 46 rustc, four trees, A): no check step of 5 s or more was open - only prewarm
    lines of b1 (browser, embed, shared) and t270 (shared) and a landing's cheap step. Builds the slots do not bound. Filed T162.
  - 13:48Z and 14:06Z (31 samples, max 8.08 and 8.97 GiB, 50 and 60 rustc, four trees, B): the first builds after the rebuild,
    every cache cold, the lane's gate and a `land-tooling` suite running beside two builders' checks. One event, not a typical hour.
  - 16:10Z (3 samples, 7.61 GiB, 21 rustc, three trees, C): two coverage builds, a crate build and the lane's lint at once.
- **Load.** The median rises with the count in A (10.2 at three, 16.8 at four) and hardly in C (23.2, 24.8): C's load is over the
  22 cores in 55% of samples at three and 60% at four. The two maxima are single events: 606.9 (02:20Z, b1's `builder-checks`
  tests of the `land` and `lane` crates, 5 rustc, a test spawning processes) and 186.2 (17:54Z, a `LOAD=1` task's `make under-load`
  in t269 beside the lane's coverage run). CPU stall, the share of a sample some task waited for a core, is 2% to 4% in A, 7%
  in C at three and four, 26% in the cold hour at four, 16% in the twelve minutes at five.
- **By CODE builders held** (a measurement's tree left out; `tables.txt` section 2b) the rows barely move: 16 of 329 holdings
  were measurements. The five-held row above is four code builders, one of them in a cold tree, and this measurement.
- **By the gate running or not** (regime C, `tables.txt` section 2c): at four trees the 90th percentile is 4.85 GiB with no gate
  step open (1.4 h) and 5.30 with one (1.3 h); load median 21.1 and 28.1. The gate adds about what a builder's wide build does.

## 2. The finding that changes the answer: 3.0 GiB of the 10 is a rust-analyzer

`rust-analyzer` (pid 674300, started 2026-11-28T14:11:16Z, a child of the coordinating session's `claude` process, cwd `/diagram`;
the plugin `rust-analyzer-lsp@claude-plugins-official` enabled in `~/.claude/settings.json`) read `RssAnon` 3,155,708 kB at 20:10Z,
20:12Z and 20:17Z. Anonymous memory's floor by hour on the 28th (minimum / 10th percentile, GiB): 11Z 0.86 / 1.11; 12Z 0.74 / 1.08;
14Z 1.36 / 2.98; 15Z 2.20 / 2.53; 16Z 2.75 / 3.11; 17Z 2.80 / 2.93; 18Z 3.19 / 3.40; 19Z 3.32 / 3.76; 20Z 3.82 / 4.02. The memory
stall (time every task waited on memory) is 22 to 29 s an hour at three and four trees in A and 55 to 92 in C.

What it costs the count: the highest sample above the floor was 7.6 GiB in A (8.43 less 0.8) and 8.1 in B (8.97 at 14:07:21Z,
before the analyzer started, less 0.9). On today's floor of 3.8 GiB either would be 11.4 to 11.9 GiB against a cap of 10.0, with no
swap - at FOUR trees. That is two events in 46 hours and not a rate: one in ordinary warm running (03:59Z), one the first builds
after a container rebuild, which a warm day does not repeat. Stopping the analyzer buys back more than any builder costs: 3.0 GiB against a three-to-four step of 0.47 GiB at
the 90th percentile. Filed T157; the setting is the GM's.

## 3. Throughput at three against four

What each figure blocks: a HAND-IN is a builder's output and everything before it is on the blocking path; minutes at the
landing tier block no builder and are not counted here.

| measure | regime | at 2 | at 3 | at 4 | rests on |
|---|---|---|---|---|---|
| hand-ins a wall hour, each counted at the trees held the instant before it | A | 6.15 (21 in 3.41 h) | 6.36 (74 in 11.64 h) | 7.80 (113 in 14.49 h) | 30 h |
| the same, a held tree-hour | A | 3.08 | 2.12 | 1.95 | |
| hand-ins in whole clock hours, by the hour's mean trees | A | median 9, 25th-75th 6-9, 4 to 11, mean 7.80 (5 hours) | median 7, 25th-75th 5-10, 0 to 11, mean 6.17 (12 hours) | median 8, 25th-75th 6-10, 0 to 10, mean 6.71 (14 hours) | 31 h |
| the same | C | - | median 7, 5 to 9 (3 hours) | 7 (1 hour) | 4 h |
| a code task's brief-to-hand-in minutes, by mean trees over its span | A | median 24.2, 25th-75th 18.8-31.1, largest 66.6 (n 17) | median 19.7, 25th-75th 13.5-25.7, 90th 36.4, largest 85.5 (n 67) | median 19.5, 25th-75th 13.8-28.7, 90th 40.1, largest 66.6 (n 96) | 163 tasks |
| the same | C | - | median 3.2, 25th-75th 1.8-14.3, largest 56.1, which is 62% of the row's 90.2 minutes (n 8) | median 25.2, 25th-75th 18.2-33.6, 90th 68.8, largest 105.1, 18% of the row's 581.2 (n 19) | 27 tasks |
| a tree's release to its next handout, minutes | A | - | - | median 0.5, 25th-75th 0.1-0.9, 90th 4.4, largest 519.0, one overnight stop that is 46% of the row's 1,123 (n 132, a pool of four with three still held) | |
| the same | C | - | - | median 1.4, 25th-75th 0.7-6.4, 90th 12.6, largest 19.1, 23% of the row's 84.4 (n 19) | |

- **Did the fourth builder add a fourth's worth? Less, and the record cannot say how much less.** In A the fourth tree added
  1.44 hand-ins an hour by the first measure - 68% of a tree's 2.12 - and 0.54 by clock hours - 9% more for 33% more trees. The
  hour-to-hour spread (0 to 11, 25th-75th 5 to 10) is several times either difference, so the honest reading is "between nothing
  and two thirds of a tree's worth".
- **The two-tree rows say the same thing more loudly: in A, hand-ins an hour did not follow the trees held.** Two trees gave 6.15
  a wall hour against three's 6.36, and the five clock hours at about two trees have the highest median of all, 9. Five hours is
  little, and a held tree is not a builder at work, but nothing in A shows the count of trees setting the pace.
- **It was not the machine that took the rest.** A task's own minutes did not move (19.7 to 19.5 at the median) and slot waits
  were 0.34 and 0.56 minutes a tree-hour (section 4). What regime A was bounded by is the coordinator: it carried and landed
  every task itself, and a held tree often waited on it. That bound is what the lane removed, so A's ratio does not carry over.
- **The warm hours since the lane are too few to compare.** C has 0.94 h at three (11 hand-ins, 8 of them tasks of a median 3.2
  minutes - closing halves and quick repairs) and 2.71 h at four (17). Since T101: 0.60 h at four (4 hand-ins), 0.20 h at five (1).
- **The coordinator's own load is not measured** (its tokens and turns a report). The proxy - how long a released tree waited for
  its next handout - is a median of 0.5 minutes in A and 1.4 in C; in C the gaps sum to 114 minutes over 15.6 tree-hours, 12%.

## 3a. The size of what was handed in, beside every per-task figure (FR-007; `t35-size.py`, `size.txt`)

Each hand-in's done commit, changed lines (added and removed): non-test code, test, and prose under `specs/`, `dev/`, `docs/`.

| regime | mean trees over the task's span | code tasks | brief-to-hand-in, median min | non-test code lines | test lines |
|---|---|---|---|---|---|
| A | 2.5 or under | 17 | 24.2 | median 210, 25th-75th 123-523, largest 1,015 | median 149, 25th-75th 78-331, largest 468 |
| A | 2.5 to 3.5 | 67 | 19.7 | median 94, 25th-75th 38-188, largest 976 | median 108, 25th-75th 44-221, largest 651 |
| A | over 3.5 | 96 | 19.5 | median 110, 25th-75th 42-211, largest 976 | median 118, 25th-75th 62-199, largest 673 |
| C | 2.5 to 3.5 | 8 | 3.2 | median 312, 25th-75th 178-724, largest 898 | median 285, 25th-75th 186-530, largest 974 |
| C | over 3.5 | 19 | 25.2 | median 224, 25th-75th 23-621, largest 1,198 | median 352, 25th-75th 56-530, largest 1,063 |

- **A at three against four is like with like in size too**: 94 and 110 non-test lines, 108 and 118 test lines at the median. So
  "a task's minutes did not move" (19.7 to 19.5) is not tasks cut smaller, and the hand-ins an hour of section 3 at three and four
  count tasks of one size.
- **A at two is not**: its 17 tasks are twice the size (210 non-test lines), which is why they took 24.2 minutes; the two-tree
  rows of section 3 are read with that beside them.
- **C's tasks are twice A's** (224 non-test and 352 test lines against 110 and 118), so C's 25.2 minutes against A's 19.5 is larger
  tasks and says nothing about the machine. C at three is 8 tasks, 3.2 minutes for 312 lines: second halves that hand in work
  already built, not a pace.
- A fix's minutes by its size, A and C together (171 fix hand-ins): under 50 code and test lines a median of 12.8 minutes (n 21);
  50 to 200, 16.9 (n 56); 200 to 600, 21.2, 25th-75th 15.0-30.0 (n 73); 600 and over, 27.5 (n 21). Section 7's threshold on a
  fix's minutes is set by these bands, never on the bare median.
- Tokens a landed task have their windows' sizes beside them in section 3c.

## 3b. The lane's queue wait (`lane.txt`)

A hand-in blocks no builder while it waits: its tree is released at the pool log's `done` line. These are the landing tier's
minutes, read because the question's premise is that the lane is no longer the limit.

| window | hand-ins | taken into a batch | hand-in to its first batch, minutes | hand-in to landed, where that commit landed |
|---|---|---|---|---|
| the lane running, before T101 (11-28 02:07Z to 19:27Z) | 87 | 64 | median 44.7, 25th-75th 10.2-294.6, 90th 336.2, largest 374.0 (n 64) | median 50.2, 25th-75th 20.2-341.3, largest 379.1 (n 36) |
| since T101 (19:27Z to 20:19Z) | 5 | 3 | median 5.2, 0.1 to 11.2 (n 3) | median 12.5, 5.0 to 15.9 (n 3) |

Before T101 the lane WAS the limit: a hand-in waited a median of 44.7 minutes for a batch, and 23 of the 87 were in no batch by
20:19Z (landed another way, handed in again under a new commit, or waiting: not traced). Since T101 three hand-ins are all the record holds. So
"the lane is no longer the limit" rests on three hand-ins and an idle lane from 19:43Z; a fifth builder's hand-ins piling up
unlanded is a thing the trial must watch (section 7's last row), since hand-ins are counted here and landings are what count.

## 3c. Tokens a landed task and the cross-blocking row (`make task-time`, 451 T532; `task-time-*.txt`)

Three windows, each with the time-weighted trees held the tool prints (FR-010):

| window (UTC) | trees held, time-weighted | tasks landed | the window's tokens, every model | a landed task | cross-blocking row, minutes |
|---|---|---|---|---|---|
| 11-27 02:00 - 07:00, the night at four (A) | 3.95 | 10 | 2,606.6M (67.4% claude-opus-5-5, 32.1% claude-fable-5-2, 0.5% claude-sonnet-5-5) | 260.7M | 0.0 |
| 11-27 10:00 - 13:00, the stretch at three (A) | 2.92 | 111 | 2,791.9M (70.5%, 29.0%, 0.5%) | 25.2M | 16.9 |
| 11-28 16:00 - 20:19, regime C | 3.61 | 27 | 3,805.0M (70.0%, 29.7%, 0.4%) | 140.9M | 22.8 |

The size of the tasks landed in each window, beside its tokens (FR-007; `t35-window-size.py` over the tool's own table of 451
T512's lines, `window-size.txt`; a bundle's lines stand on each of its tasks' rows):

| window | tasks landed | non-test lines a task | test lines a task | tokens a landed task | tokens a changed line (non-test and test) |
|---|---|---|---|---|---|
| the night at four | 10 | median 122, 25th-75th 0-409, largest 690 | median 145, 25th-75th 12-179, largest 556 | 260.7M | 656k (3,973 lines) |
| the stretch at three | 111 | median 130, 25th-75th 66-275, largest 12,768 | median 96, 25th-75th 34-148, largest 1,555 | 25.2M | 53k (53,075 lines) |
| regime C | 27 | median 148, 25th-75th 92-228, largest 1,200 | median 86, 25th-75th 0-352, largest 1,063 | 140.9M | 337k (11,290 lines) |

- **Size accounts for none of the swing.** The landed tasks' median size is within a fifth across the three windows (122, 130
  and 148 non-test lines), and tokens a changed line swing twelvefold as tokens a task swing tenfold.
- **Tokens a landed task cannot be read against the trees held in these windows.** The figure swings tenfold, 25.2M to 260.7M,
  on WHEN the landings fell: in the night at four five batch rows of the tool's second-tier table end not landed and 10 tasks landed in five hours;
  the backlog then landed in the stretch at three, 111 tasks in three hours. Neither figure is what a tree more costs. The model
  mix is steady across the three (67% to 70% of tokens on the session's model), which is the one thing these rows do say.
- **The cross-blocking row cannot compare three with four as built.** It counts a free tree left unfilled during a landing only
  "while fewer than 3 trees were held" (`rust/gate/crates/measure/src/measure/task_time/cross.rs`, its default where `L7R_BUILDERS`
  is unset), so with a pool of four it is zero whenever three or four are held: 0.0 at 3.95 trees by construction. Reading a
  trial at five needs `L7R_BUILDERS=5` on the `make task-time` command.
- Both belong to T159's reading: SC-005's comparison needs a like window after the lane at each count, and none exists yet.

## 4. The build slots

`L7R_BUILD_SLOTS` 2 and `L7R_BUILD_SLOTS_SMALL` 1 (`rust/gate/crates/rustc/src/rustc/slot.rs`). `slot-wait` lines written from a
builder's tree, scratch waits left out; a tree-hour is an hour of one held tree.

| regime | trees | tree-hours | waits | minutes waited | a tree-hour | one wait, s: median / 90th / largest | share of check steps + waits |
|---|---|---|---|---|---|---|---|
| A warm | 2 | 6.8 | 7 | 1.3 | 0.20 | 5.6 / 52.5 / 52.5 | 1.9% |
| A warm | 3 | 34.9 | 35 | 11.7 | 0.34 | 10.0 / 60.0 / 70.4 | 4.0% |
| A warm | 4 | 58.0 | 105 | 32.3 | 0.56 | 9.6 / 49.5 / 141.3 | 5.1% |
| B cold | 4 | 4.6 | 13 | 16.5 | 3.57 | 45.0 / 241.0 / 272.5 | 20.5% |
| C warm | 3 | 2.8 | 3 | 0.5 | 0.19 | 13.2 / 13.6 / 13.6 | 1.1% |
| C warm | 4 | 10.8 | 89 | 21.4 | 1.98 | 3.0 / 43.2 / 103.7 | 10.4% |
| C warm, without `make under-load` | 4 | 10.8 | 38 | 12.5 | 1.15 | largest 81 | 6.4% |
| C, five live | 5 | 1.0 | 4 | 0.2 | 0.19 | 1.0 / 9.1 / 9.1 | 1.4% |

- One item is over a tenth of C's total: a `LOAD=1` task's `make under-load` in t269 (51 waits, 8.9 of the 21.4 minutes, four of
  them 100 to 104 s at 19:51:59Z). Since T101 the four-tree figure is 4.18 minutes a tree-hour, two thirds of it that one run.
- A builder's check steps are 8 to 17 minutes of a held tree-hour; its slot waits at four trees are 0.6 to 2.0. **The slots are
  not the next limit at four**: under 4% of a builder's hour.
- **What five implies (an extrapolation).** A's steps are +0.14 and +0.22 minutes a tree-hour for each tree added: about 0.8 at
  five. C's step from three to four is six-fold on 2.8 tree-hours at three, which is too little to project from: 2 to 7 minutes a
  tree-hour at five is as close as it goes. A cold hour is the exception at any count (3.57 at four).
- The landing's own waits (a median of 4.5 to 6.0 s warm, largest 132.8 s) block no builder.

## 5. What a fifth would meet

- **Memory, typical: it fits.** By the three-to-four steps (median -0.05 to +0.22 GiB, 90th -0.02 to +0.47) five trees would sit
  at a median of 3.9 to 4.2 GiB and a 90th percentile of 5.1 to 5.6 on today's floor. This is an extrapolation from two pairs of
  rows whose steps disagree in sign; take it as plus or minus 0.5 GiB. The twelve live minutes at five read 4.74 / 6.63 / 7.18,
  above that range: b2 is cold and the floor rose to 3.8 in the same hour.
- **Memory, worst: it does not fit today, at four or five.** The tail is set by which builds coincide (section 1), not by trees;
  a fifth tree adds a quarter more handouts and so more chances, not a larger coincidence. See section 2.
- **Processor: the resource nearest its limit, and not yet at it.** `cpu_some`, the share of a sample in which some task waited for
  a core, is 7% at four trees in C and 16% in the twelve minutes at five (26% in the cold hour at four). load1 is over the 22 cores
  in 60% of warm samples at four and 79% at five, but load1 also counts tasks blocked on the disk, which 462 T562's record found
  busy today, so it overstates the wait for a core. The record has no warm hour at five to say what either does to a task's minutes.
- **The slots: not yet** (section 4).
- **The coordinator**: not measured; its turnaround proxy rose from 0.5 to 1.4 minutes between A and C at the same count.
- **The work**: `make builder-next` named 22 open tasks at 20:13Z, so the queue is not short; whether five at once overlap in
  their crates and conflict at hand-in is not in the record.

## 6. How a fifth tree is added and handed out

b2 was made at 20:06:40Z (`"event":"make"` in the pool's log, held by 461 T120), so the first command has been run.

- **To make one more tree** (cold; refused at the cap otherwise): `L7R_BUILDER_POOL=5 make builder-brief T=<task> F=<feature>
  KIND=<kind> ...` with every tree held. The cap (`builder_pool::CAP`, 4) is consulted only when no tree is free
  (`rust/gate/crates/task/src/builder_tree.rs`, the refusal after the free-tree loop).
- **To hand b2 out again**: nothing special. A handout takes the first FREE tree in the registry's order (t269, t270, t271, b1,
  b2) before it looks at the cap, so `make builder-brief` reaches b2 whenever the other four are held. `make builder-trees` prints
  "5 of 4 (the cap, L7R_BUILDER_POOL)" meanwhile, which is true and harmless.
- **`L7R_BUILDERS=5` on a make command** changes only the count `make builder-next` and `make task-time` print.
- **What else reads the count, and cannot be raised by a running session**: the pool-idle Stop guard
  (`rust/guard/src/guards/pool_idle_hooks.rs`) and the scratch sweep's kept trees (`scratch_sweep_hooks/sweep/evict.rs`) read
  `L7R_BUILDERS` in the HOOKS' environment. The session's process holds no `L7R_` variable (`/proc/7015/environ`) and no settings
  file sets one, so both run at the constant, 4. Raising it needs the constant changed (`rust/guard/shared/src/builder_queue.rs`)
  or an `env` entry in a settings file, which is the GM's to add. Until then:
  - the idle guard is silent with four held and b2 free - nothing refuses a stop that leaves the fifth unfilled; it refuses
    nothing it should not;
  - the sweep does not keep b2's cache while b2 is free. The cache is 61 GB of its 100 GB budget (`L7R_CACHE_BUDGET_GB`; `disk::BUDGET_GB` in `scratch_sweep_hooks/disk.rs`) with
    278 GB of disk free, so nothing is taken tonight; past the budget, b2 goes first and its next handout is cold (166 to 198 s
    for a first `builder-checks`, 451 T520).
  Filed T161 (one recorded count the gate, the guard and the sweep read).
- **To go back to four**: stop handing b2 out. `make builder-tree-drop TREE=/diagram/.clones/diagram-backlog-b2 REASON="<two words or more>"` removes it and its cache.

## 7. The recommendation, and what would change it

**Run five for eight warm hours and read it; deal with the rust-analyzer first (T157).** Not "five, settled": the record
holds twelve minutes at five. Not "stay at four": nothing measured says four is the machine's limit, and the trial costs one cold
tree, already paid.

Why eight hours: FR-010 calls a window like another only at eight hours or more of builder work with its time-weighted trees held
stated, and no window since the lane reaches that at any count (C is 4.1 h, 2.7 of them at four). Hand-ins a clock hour spread
from 5 to 10 at the quartiles, so eight hours give a mean good to about 0.9 an hour, and a fifth tree's whole worth is about 1.7.
That tells "a full fifth" from "nothing" only roughly. The per-task figures decide
sooner, so read all of these (`t35-analyze.py`; T163 files them into `make sampler-report`), five against four, warm hours since
T101 only:

| read | at four (this record) | five is carried if | back to four when |
|---|---|---|---|
| `oom_kill` | 0 in 46 h | 0 | any rise: at once |
| `anon` | 90th 5.15 GiB, max 7.02 (C) | 90th under 7 | one sample over 9.0 GiB, or over 8.0 for a minute: stop the analyzer first (below), then drop the fifth |
| `mem_full_us`, s an hour | 55 (C), 29 (A) | under 180 | over 180 for an hour (5% of the time) |
| `cpu_some_us`, s a sample, median | 0.7 (C), 2.6 in the cold hour | under 2.0 | over 2.0 across an hour, or load1's hourly median over 44 |
| a fix's brief-to-hand-in, median minutes, in its size band (code and test lines of the hand-in; section 3a) | 16.9 at 50 to 200 lines, 21.2 at 200 to 600 | each band within a quarter of four's | either band's median over half again four's (25 and 32 minutes) with eight or more fixes in the band |
| slot-wait, minutes a tree-hour | 1.15 (C), 0.56 (A) | under 5 | over 5: try `L7R_BUILD_SLOTS=3` before dropping a tree |
| release to next handout, median minutes | 1.4 (C) | under 3 | over 3: the coordinator is the limit, a tree more adds nothing |
| hand-ins a clock hour, read beside the hand-ins' median size (section 3a: 110 non-test and 118 test lines in A at four, 224 and 352 in C) | median 7 (C, 4 hours), 8 (A, 14 hours) | median 9 or more at a size no smaller than four's window | at or under 7 at a like size: the fifth added nothing |

| hand-in to landed, median minutes (`t35-lane.py`) | 50.2 before T101 (n 36), 12.5 since (n 3) | under 30 | over 30, or more than six hand-ins in no batch: the lane is the limit again, and a tree more adds hand-ins that do not land |

To stop the analyzer: the session runs `kill <pid>` on the `rust-analyzer` under its own `claude` process (pid 674300 at 20:17Z;
the plugin starts a fresh, small server at its next LSP call); to keep it off, the GM sets
`rust-analyzer-lsp@claude-plugins-official` to false in `~/.claude/settings.json` (its line 263). T157 measures which.

Every threshold in the two right-hand columns is a GUESS, a knob set here from these rows and to be moved by the trial.

**The trial was started out of this order.** b2 was made at 20:06:40Z with the analyzer still running and the hooks still reading
four. The count's record is `dev/audits/builder-count.md`, written with this record: four, with five on trial. The two constants
(`builder_queue::BUILDERS`, `builder_pool::CAP`) are source, which a measurement's builder does not edit
(`scripts/container/builder-brief.md`, "THE FOUR KINDS": a measurement changes no source and its report is the next builder's
brief; `builder_brief_hooks.rs` refuses a measurement that orders a source edit). T159 sets them to five, on trial, as its FIRST
step and reads the trial as its second, with the stale "(3)" beside `L7R_BUILDERS` in `scripts/container/builder-brief.md`,
`docs/process-decisions.md` and `scratch_sweep_hooks/sweep/evict.rs`.

## 8. Levers filed

| task | lever | what it is worth, from this record |
|---|---|---|
| 461 T157 | the session's rust-analyzer: stop, bound or restart it | 3.0 GiB of 10; the memory stall 2 to 3 times A's |
| 461 T159 | set the constants to the trial's five now, then read the trial against section 7 | the hooks cover the fifth tree; the answer this record cannot give |
| 461 T161 | one recorded count the gate, the guard and the sweep read | the idle guard and the sweep follow a trial without a relaunch |
| 461 T162 | trace the builds the slots do not bound (46 rustc, 8.43 GiB, 03:59Z) | the one warm episode within 1.6 GiB of the cap |
| 461 T163 | `make sampler-report` prints these tables | this reading in one command, not a script |
