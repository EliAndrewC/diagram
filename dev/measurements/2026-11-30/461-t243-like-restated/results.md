# 461 T243: D12's likeness test restated (load dropped), and T198 and T202 rerun over its first LIKE window

Load this file when: you are weighing D12's likeness test (`after-figures.py`'s `LIKE_*` knobs), or reading feature 461's after
figures or its scheduling replay beside the night's.

Measured 2026-11-30 at about 11:30Z-12:30Z by the 461 T243 builder in diagram-backlog-b1 (at develop 5d1b53c9b1), from the clone's
sources under `/diagram/.clones/diagram-backlog/.git`. The reference is the night, 2026-11-27 04:30Z to 14:29Z
(`dev/measurements/2026-11-27/461-t01-night-tokens/ref-0430-1429.json`: 3.19 trees held, median load 14.1 on 22 cores).

## T243: the test restated

**The choice.** T242 left two routes: drop load from D12's test, or test slot-wait minutes per tree-hour instead. The record is
silent between them, so the session took the algorithmically easier route: **load is dropped**. A window is LIKE when it spans
8 h or more and its trees held are within 0.5 of the night's. Its median load is printed beside it, not tested. Why: under the
three tiers the host sits at its build-slot ceiling (T242: 672 slot-wait minutes in 14.8 h after the switch against 16.5 in the
night's 10 h; gate-free load at 3 trees 28.2 against 10.2), so load measures the slots, not the work offered, and no restatement
of the load band held. The audit entry: `dev/audits/likeness-test-bands.md` (what it costs, the routes priced, what reopens it).

**In the script.** `after-figures.py` gained the knob `LIKE_LOAD`: `report` (the default, the restated test) or `band` (the old
third condition). With `LIKE_LOAD=band`, T31's `like` line and T198's scan reproduce, apart from the knob line's new field and
the windows the later samples add (observed 2026-11-30, method: `diff` against `461-t31-after/output-like.txt` and
`461-t198-like-scan/output-scan-from-0846.txt`).

**The scan** (`output-scan-restated-from-0846.txt`): 113 window starts from 2026-11-29T08:46Z, 10-minute steps. 49 pass, every
start from 19:26Z to 03:26Z (2.69-3.31 trees, load 21.2-27.2). The first LIKE window is **2026-11-29T19:26Z to 2026-11-30T03:26Z**,
as T242 found: 2.69 trees, 21.53 tree-hours, median load 21.8 (0.99x of 22 cores) against the night's 14.1.

- **On the band's edge.** 2.69 is the band's lower bound (3.19 - 0.5) to two places. Starts from 19:36Z hold 2.76 and more. The
  brief asked for the first LIKE window, so the reruns are over it.
- **The host is not like the night's.** Slot waits ran 5.21 minutes a tree-hour against the night's 0.40 (13 times;
  `make sampler-report`, both windows). The restated test is blind to this by construction; every figure below carries it.

## T198: T31's after figures over 19:26Z-03:26Z

**The window's landings were not the lane's.** On the evening of 2026-11-29 the GM took a direct route ("if this landing doesnt
work we should take more drastic action"; then "if there are e.g. test failures, future runs will catch them and this is
blocking EVERYTHING"): main was fast-forwarded to develop by hand at about 22:22Z (f844f7ffce), 01:47Z and 03:23Z (08ad203da2), and
the boxes were ticked by hand commits (c5e9c576da, 2badf4bc17). `make land` landed nothing in the window. So `make task-time`
reports **0 tasks landed**: it counts a landing's `end` Phase row with `landed`, and none was written. The on-main reading below
counts the boxes ticked on main instead (`after-figures.py ticked`), which credits the window with work built before it (T31,
T83 and the rest of the afternoon's hand-ins reached main at f844f7ffce). Filed as a task: `make task-time` counts no task that
reaches main by another route.

| figure | the night | T31's after window, 08:46Z-16:46Z | this window, 19:26Z-03:26Z | source |
|---|---|---|---|---|
| likeness | the reference | NOT LIKE (trees) | LIKE (restated test; the old one fails on load) | `output-like.txt` |
| builder trees held, time-weighted | 3.19 | 1.51 | 2.69 (sampler mean 2.81) | `output-figures-1926-0326.txt` |
| tree-hours held | 31.80 | 12.08 | 21.53 | the same |
| median load on 22 cores | 14.1 | 12.1 | 21.8 | the same |
| slot-wait minutes a tree-hour | 0.40 | - | 5.21 | `sampler-1926-0326.txt` |
| tasks landed (`make task-time`) | 120 | 41 | 0 (no `make land` landed) | `task-time-1926-0326.txt` |
| boxes ticked on main | - | - | 82 (461 41, 464 28, 462 13) | `output-ticked-1926-0326.txt` |
| tasks handed in to develop | (no develop) | 56 in 38 hand-ins | 53 in 58 hand-ins, plus 6 repair hand-ins and 3 batch fix-ups | `handed-in-1926-0326.txt`, the pool log |
| per tree-hour held | 3.77 | 3.39 main / 4.64 handed in | 3.81 ticked / 2.46 handed in | the rows above |
| per wall hour | 12.0 | 5.1 / 7.0 | 10.3 / 6.6 | the same |
| cross-blocking (a task waited on a landing), same tool | 178.6 min (17.9 a wall hour) | 89.5 (11.2) | 71.3 of 493.3 blocking (8.9) | the task-time header |
| landings' side blocking | 522.4 of 599.8 min | 0.2 of 206.9 | 0.5 of 341.9 | the same |
| `make land` attempts | 39 | 10 | 11: 0 landed, 5 refused before a gate, 6 gate red | the event log |
| develop-to-main batch runs | - | 16 over 10 batches, 4 landed | 18 over 6 batches (lane-23 to 28): 13 gate red, 1 green, 4 refused before a gate; 9 changes landed in 2 batches, the rest by the direct route | `output-lane-1926-0326.txt` |
| the correctness tier | - | 55 runs, 3 red, median 0.9 min | 84 runs, 8 red (all `rust-changed`), median 1.8 min, total 229.1; 14 changes ejected | the same |
| hand-in to develop / develop to main | - | 40, median 2.0 min | 61, median 4.5 min / 57, median 70.8 min, 4 open | `tier-counts-1926-0326.txt` |
| holds | - | 60.6 min | 18.5 min over 5 holds | `output-lane-1926-0326.txt` |

### Tokens (FR-006)

4,055 calls in 93 transcripts, all of the coordinator's session (no other main session had a call). Per task: the develop reading
divides by the 53 tasks handed in, the on-main reading by the 82 boxes ticked.

| actor | the night: output / cache read per task | T31 after, handed in | this window, handed in | this window, ticked on main | window totals: output / cache read / cache write |
|---|---|---|---|---|---|
| builders | 33.6k / 7.08M | 22.8k / 4.86M | 31.4k / 5.97M | 20.3k / 3.86M | 1.66M / 316.41M / 8.41M (59 transcripts, 2,708 calls) |
| repair builders | 0 / 0 | 2.9k / 0.64M | 2.5k / 0.44M | 1.6k / 0.28M | 0.13M / 23.07M / 0.93M (9) |
| review agents | 7.2k / 0.18M | 3.9k / 0.40M | 4.7k / 0.59M | 3.1k / 0.38M | 0.25M / 31.14M / 1.60M (22) |
| other agents | - | 0.4k / 0.07M | 3.2k / 0.90M | 2.1k / 0.58M | 0.17M / 47.74M / 0.54M (2) |
| the coordinator | 3.6k / 3.95M | 3.2k / 3.97M | 6.7k / 5.05M | 4.3k / 3.27M | 0.35M / 267.78M / 0.84M (530 calls) |
| all | 44.5k / 11.21M | 33.2k / 9.94M | 48.5k / 12.95M | 31.4k / 8.37M | 2.57M / 686.14M / 12.32M |

- **Booked units.** Handed in: 52 of 53 tasks book tokens; output median 32.5k, cache read median 5.14M a unit (the night 56.6k,
  10.20M). Task size is 0 lines in every row: T512's table is empty, since no task landed by `make land`.
- **The coordinator's share**: 39.0% of the cache read and 13.6% of the output (the night 35.2% and 8.2%).
- **Advisor**: 0.19M out / 1.60M in, the review and other agents'. Builders made none.
- **Per hour**: a wall hour 0.32M output and 85.8M cache read; a tree-hour 31.9M cache read (the night 0.53M, 134.8M, 42.3M).
- **Models**: Opus 5.5 for all but 10 calls (6 builders', 4 review agents' Sonnet 5.5).

### What T198 says

Under the restated test this window is like the night by trees held, so T31's caveat (1.51 trees against 3.19) is gone. Two others
take its place: the host ran 13 times the night's slot waits, and main moved only by the GM's direct route, so the on-main figures
are a hand route's, not the lane's. Read on the develop side, which is the builders' own work: 2.46 tasks handed in a tree-hour
against the night's 3.77 landed, at 48.5k output and 12.95M cache read a task against 44.5k and 11.21M. The lane itself landed 9
changes in 18 batch runs, 13 of them gate reds.

## T202: T83 part 2 over 19:26Z-03:26Z

**T83's world no longer stands for this window.** Asked of T83's world (one commit, no origin/main ref, no archive parts), today's
reader picks 461 T101's repair r25 at all 68 briefs (`output-t202-verdicts-t83world.txt`): its rule 4 asks origin/main whether an
ejected task is ticked, the world had no origin/main, so a repair of 2026-11-28 that main had long answered read as owed. The
three-tier world (`REPLAY_TIERS=1`, below) answers r25 and is the one read here.

**The record as it stood**: classes perf then bugfix, no feature line, the same at both ends of the window. 68 briefs: 461 19, 462
17, 464 32 (57 fixes, 3 build-halves, 3 closing-halves, 3 fix-ups, 2 measurements; 10 of them repairs).

| | today's reader, the three-tier world | the same, no repair owed (`REPLAY_NO_REPAIRS=1`) |
|---|---|---|
| the pick | an owed repair at all 68: r30 (461 T177) 19:53Z, 3; r29 (462 T600) 19:57Z-21:03Z, 6; r48 (461's close-out record) 22:35Z-23:39Z, 20; r52 (464 T55) 00:02Z-03:21Z, 39 | 461 T159 (perf) at all 68 |
| matched the pick | 1 (461 T177 at 19:53Z) | 0 |
| tie-break only | 0 | 42 (perf briefs below a perf pick: the benefit order, not modeled) |
| **given to work ranked below the pick** | **67** | **26** |
| - on a recorded SCHED_OK | 48 | 26 |
| - on none | 19 (22:35Z-23:39Z, all below r48) | 0 |

Sources: `output-t202-verdicts.txt`, `output-t202-escapes.txt`, `output-t202-verdicts-norepairs.txt`, `output-t202-escapes-norepairs.txt`.

- **The repair column judges the window by a rule it did not have.** An owed repair ranks first of all only since 461 T234
  (af3044adc0, 2026-11-30T07:33Z), after the window; `make repair-moot` (464 T97) came at 04:46Z. The briefs' own SCHED_OK grounds
  name other picks (T159, a fix-up, a red develop), so the live reader did not put these repairs first. Of the four repairs, r48 and r52 were the stale lane-24/25 ejects
  whose reverts the session undid by hand (0a5af48a17, 66103ae43e), mooted at 2026-11-30T04:54Z. So 59 of the 67 departures stood
  below a repair there was no work in. r29 was real: owed from 2026-11-29T03:40Z, briefed only at 2026-11-30T10:17Z (31 h), and
  6 of the window's briefs passed it.
- **The class column is T83's question.** With no repair owed the pick was 461 T159 throughout (it raises the builder count to
  five, the GM's to approve). 26 free trees went to work below it, every one on a SCHED_OK: 7 naming T159 as the GM's (19:53Z-20:29Z),
  the rest on grounds the live tool asked for (an owed fix-up, a red develop, "the policy's picks above are handed in and waiting to
  land"). 22 more escapes fell on briefs this column reads as tie-breaks: their grounds are "ranked by benefit" and the like, the
  perf order by benefit (461 T220) that `analyze.py` does not model. So 26 to 48 of 68 briefs departed, all on a ground; none on
  none. T83's afternoon: 42 of 59, 41 on SCHED_OK, 1 on none.
- **r34's disagreement** (T202's second half) was traced by T198's builder: the reader changed under it (461 T114, 8d835d6dcc);
  `dev/measurements/2026-11-30/461-t198-like-scan/results.md`.
- **All 144 SCHED_OK escapes from 19:26Z** (61 in the window): 95 have no brief row within 3 s (a refused or repeated brief).

## What was run

From the tree's root, `R=dev/measurements/2026-11-29/461-t31-after`, `U=dev/measurements/2026-11-29/461-t83-us6`,
`N=dev/measurements/2026-11-27/461-t01-night-tokens`, `O=dev/measurements/2026-11-30/461-t243-like-restated`,
`W="2026-11-29T19:26:00Z 2026-11-30T03:26:00Z"`:

    python3 -I $R/after-figures.py scan $N/ref-0430-1429.json 2026-11-29T08:46:00Z > $O/output-scan-restated-from-0846.txt
    LIKE_LOAD=band python3 -I $R/after-figures.py like $N/ref-0430-1429.json 2026-11-29T08:46:00Z 2026-11-29T16:46:00Z | diff - <(head -2 $R/output-like.txt)   # the knob line only
    make task-time SINCE=2026-11-29T19:26:00Z UNTIL=2026-11-30T03:26:00Z   # cut to its first 254 lines: $O/task-time-1926-0326.txt
    make tier-counts SINCE=2026-11-29T19:26:00Z UNTIL=2026-11-30T03:26:00Z > $O/tier-counts-1926-0326.txt
    make sampler-report SINCE=2026-11-29T19:26:00Z UNTIL=2026-11-30T03:26:00Z > $O/sampler-1926-0326.txt
    make sampler-report SINCE=2026-11-27T04:30:00Z UNTIL=2026-11-27T14:29:00Z   # the night's slot-wait column, 0.40
    python3 -I $R/after-figures.py figures $W $O/task-time-1926-0326.txt --json $O/after-1926-0326.json > $O/output-figures-1926-0326.txt
    python3 -I $R/after-figures.py like $N/ref-0430-1429.json $W > $O/output-like.txt
    python3 -I $R/after-lane.py $W $R/after-figures.py > $O/output-lane-1926-0326.txt
    python3 -I $R/after-figures.py handed $W > $O/handed-in-1926-0326.txt
    python3 -I $R/after-figures.py ticked 1e99012493 9da8ae01e9 > $O/output-ticked-1926-0326.txt   # main at the window's two ends
    # ticked-on-main-1926-0326.txt: its `<feature> T<n>` lines
    LANDED_EXTRA=$O/ticked-on-main-1926-0326.txt python3 -I $R/after-tokens.py $W $O/task-time-1926-0326.txt $O/calls-1926-0326.tsv > $O/output-tokens-main-1926-0326.txt; gzip -9 $O/calls-1926-0326.tsv
    LANDED_EXTRA=$O/handed-in-1926-0326.txt python3 -I $R/after-tokens.py $W $O/task-time-1926-0326.txt > $O/output-tokens-develop-1926-0326.txt
    python3 -I $R/after-figures.py extract $W $O/kept   # the figures rerun from kept/ match but for the source line

For T202, from `$U`, with `REPLAY_BIN` a copy of the tree's `l7r-gate` (develop 5d1b53c9b1, copied so no rebuild moves it
mid-run) and `REPLAY_POLICY=dev/builder-policy.txt` of the tree:

    REPLAY_TIERS=1 python3 -I replay.py run $W <scratch>/replay-1926-0326-tiers.jsonl                        # the three-tier world
    REPLAY_TIERS=0 python3 -I replay.py run $W <scratch>/replay-1926-0326-t83.jsonl                          # T83's world, for the why
    REPLAY_TIERS=1 REPLAY_NO_REPAIRS=1 python3 -I replay.py run $W <scratch>/replay-1926-0326-norepairs.jsonl  # no repair owed
    # each copied to $O and gzipped
    python3 -I analyze.py $O/replay-1926-0326-tiers.jsonl share --json $O/rows-1926-0326.jsonl > $O/output-t202-verdicts.txt
    python3 -I analyze.py $O/replay-1926-0326-t83.jsonl share > $O/output-t202-verdicts-t83world.txt
    python3 -I analyze.py $O/replay-1926-0326-norepairs.jsonl share --json $O/rows-1926-0326-norepairs.jsonl > $O/output-t202-verdicts-norepairs.txt
    python3 -I escapes.py $O/rows-1926-0326.jsonl 2026-11-29T19:26:00Z 2026-11-30T03:26:00Z $O/sched-ok-escapes-from-1926.jsonl > $O/output-t202-escapes.txt
    python3 -I escapes.py $O/rows-1926-0326-norepairs.jsonl 2026-11-29T19:26:00Z 2026-11-30T03:26:00Z $O/sched-ok-escapes-from-1926.jsonl > $O/output-t202-escapes-norepairs.txt

`sched-ok-escapes-from-1926.jsonl`: the guard log's `make` escapes of rule `sched-ok` from 19:26Z (`~/.claude/guard-log/*.json`,
`event` `escaped`), 144 rows, 61 of them inside the window.

### The scripts, extended in place

- `after-figures.py`: `LIKE_LOAD` (above); `handed W0 W1`, the window's hand-ins as `LANDED_EXTRA` lines (T31's list reproduces:
  56 tasks in 38 hand-ins); `ticked A B`, the boxes ticked on main's first parent between two commits, by the commit that ticked
  them.
- `$U/replay.py`: `REPLAY_BIN` and `REPLAY_POLICY` name the binary and today's policy (T83's t269 paths the default);
  `specs/*/archive/` is kept in the world (a fix: the tick archives ticked boxes into parts, which `done_text` reads, and T83's
  worlds, built when the parts were already on main, read none of them as ticked); `REPLAY_TIERS=1` builds the three-tier world
  (the clone's objects borrowed, origin/main, develop and staging set from the clone's reflogs at the brief's second, each done ref
  at its hand-in's own commit, the clone's `dev/switches.json`); `REPLAY_NO_REPAIRS=1` leaves the world's repairs log empty.
- `$U/analyze.py`: a pick that is an owed repair ranks above every class (`rank_of`'s key 0), and a repair printed as
  `builder-next:  464:T55` (no feature key) is read. T83's part 2 verdicts reproduce (`diff` against `output-part2-verdicts.txt`:
  the source line only). Not modeled: the perf class's order by benefit (461 T220), so a perf brief below a perf pick of larger
  benefit reads as a tie-break.
