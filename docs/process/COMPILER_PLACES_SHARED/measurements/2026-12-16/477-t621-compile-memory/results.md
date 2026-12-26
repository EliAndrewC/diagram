# 477 T621: why the memory gate admitted builders that then ran the containers to 9 GiB

Measured 2026-12-16 ~15:20Z by 477 T621's builder, read-only, over the sampler's two files on disk (12,861 samples with the
shared cap read, 2026-12-15T01:32:47Z to 2026-12-16T15:20:41Z, 37.8 h) and the build slots' start marks (`holds.1.jsonl`,
`holds.jsonl`, 2026-12-14T15:19Z on). The task asked a week: the sampler keeps one file and one rotated (`mem-samples.1.jsonl`),
so 37.8 h is all that is on disk; the figures below are over that.

## The case (the GM, 2026-12-16 ~14:2xZ: 6.6 GB free with 2 of 5 trees at work)

`case-samples.txt`, `case-holds.txt`:

- 14:18:28Z the shared slice read 3.77 GiB in use (6.69 GB free of the 10.74 GB cap), 2 trees held, the handout's line 5.19 GiB:
  a handout passes.
- 14:18:32-14:22:38Z compiles started in five lanes at once: b1's dependents check and builds (wide, then the room slot), b2's
  dependents check of every gate crate one after another in the ROOM slot (`check room`, 30 holds), the lane gate's workspace
  coverage build (wide, -j 10) and its lint passes (small lane), b3's pre-warm (wide), b1's `make decide` tool build (wide) and
  the lint head start's lint-fix (overflow into a wide slot).
- 14:22:52Z 19 rustc at once; 14:23:27Z 9.05 GiB in use (9.72 GB), 12 rustc, 3 trees held. memguard killed a rustc
  (`l7r_gate_measure`, 0.9 GB) and the lane's runner (0.9 GB).

The gate read the instant before the compiles, and nothing it read could see them coming: every lane but the wide one opens on
its own count (room, small, overflow), and each cargo call runs at cargo's default -j (22 cores) but the workspace coverage
build's -j 10, so the slots bound the number of cargo CALLS (about four or five at once), never the number of rustc.

## Figures

`compile-memory.py` -> `compile-memory.txt` (shared `used`, anon + kernel, GiB):

| concurrent rustc | samples | p50 | p90 | p99 | max |
|---|---|---|---|---|---|
| 0 | 2,533 | 3.45 | 4.40 | 5.13 | 5.93 |
| 1-4 | 7,637 | 4.79 | 5.86 | 6.80 | 8.52 |
| 5-9 | 1,872 | 5.74 | 6.90 | 7.94 | 9.00 |
| 10-14 | 600 | 6.68 | 7.93 | 9.09 | 9.64 |
| 15-19 | 170 | 7.45 | 8.50 | 9.56 | 9.57 |
| 20-29 | 40 | 8.34 | 9.36 | 9.48 | 9.48 |
| 30+ | 9 | 9.33 | 9.73 | 9.73 | 9.73 |

- Least squares over every sample: used = 3.83 + 0.235 x rustc + 0.101 x trees held (GiB). A rustc running adds 0.235 GiB on
  the mean; a tree held, its builder's claude process and tools with nothing compiling, adds 0.10.
- No compile running (rustc 0), the slice reads the same at every count of trees held: p50 3.73 / 3.45 / 3.23 / 3.60 / 3.77 /
  3.46 GiB at 0 / 1 / 2 / 3 / 4 / 5 trees (p90 4.16-4.70). The builders' own memory does not move the line; their compiles do.
- From a reading, the next five minutes' peak (the instant gate's blind spot): from a reading in the 3 GiB band the peak reached
  9.36 at the most, from 4 GiB 9.73; the rise over five minutes p50 1.12, p90 2.52, p99 4.07, max 6.02 GiB. A reading is no
  bound on the room a handout leaves, whatever its line.
- 29 samples at or over 9.0 GiB, 59 at or over 8.6, in 37.8 h.

`holder-peaks.txt` (`make holder-peaks`, its 48 h window): each compile kind's peak over its base, read ALONE / NO-WIDE / ANY;
the regression's mean add of a live span: a workspace coverage build 1.85 GiB, a coverage build of 1-9 crates 0.96, a tool build
0.74, a test build 0.67, a pre-warm 0.61, a lint pass 0.57. The highest sample with no coverage build live, 9.73 GiB at
2026-12-16T04:49:52Z, was two `l7r-gate` tool builds (wide) and a test build (small): three cargo calls, 33 rustc.

`holds-by-step.txt`: the slots' 13,431 takes by step and lane in the window. Not every compile is counted by the peaks: the
dependents' compile (`check`, 477 T281: 1,560 wide and 250 room takes) closes with no `Phase` line `holder-peaks` reads (2,043
marks "of a step no Phase line closes"), and the room slot - the 472 T11 trial, opened on the same instant reading of the
shared cap - was taken 935 times.

## What it settles for the levers (the GM's shape)

- Compiles: the lever is the number of rustc at once, machine-wide, not the number of cargo calls. On these samples a total
  under 10 rustc held the slice at p99 7.94 and max 9.00 GiB; 10-14 reached p99 9.09. A slot count sized in memory is so slots x
  a fixed -j (every slot-taking cargo call, the tool builds and pre-warm among them) at about 9 rustc, against today's 2 wide + 1
  room + 1 small + overflow lanes at -j 22. The throughput such a -j costs a cold wide build is not measured here.
- Builders: a builder's non-compile memory is 0.10 GiB on the mean (the fit), and the rustc-0 floor does not rise from 0 to 5
  trees, so memory alone bounds the count only far past today's 5; the count's binding figure is the compile slots' wait, once
  every compile is behind them.
- The instant reading: no line on it bounds the next five minutes (rise max 6.02 GiB); it can retire once the two above stand.

## Limits

- Ten-second samples miss short peaks; a rustc's memory ranges widely (0.9 GB for `l7r_gate_measure`'s), so 0.235 GiB is a
  mean, not a bound.
- memguard's kills are the laptop's (SIGKILL from outside), not this cgroup's `oom_kill`, so the samples do not mark them;
  the case's two are the GM's report.
- 37.8 h, not the week the task named (one rotation kept).
