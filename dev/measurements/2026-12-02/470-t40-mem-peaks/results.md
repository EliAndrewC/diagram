# 470 T40: the memory peaks behind the handout line (measured 2026-12-02)

The question: from the samples, one builder's compile peak, the correctness tier's peak, the lane gate's peak and the worst
coincident sum; then the largest builder count N whose peaks plus both runners' stay under memguard's kill point, and the 470 T38
knob values (`RESERVE_BYTES`, `REFUSE_FRAC`, `MEM_LINE_DOWN_S`) that allow it.

## Method

```
cd /diagram/.clones/diagram-backlog/.git && python3 -I <tree>/dev/measurements/2026-12-02/470-t40-mem-peaks/peaks.py \
  l7r-events/samples/mem-samples.1.jsonl l7r-events/samples/mem-samples.jsonl l7r-lane/lane.jsonl 2026-12-01 2026-12-02T09:36
```

The output is `out.txt`. The window is 10,594 samples, one every 10 s, from 2026-12-01T02:37Z to 2026-12-02T09:35Z. The figure
read is `shared.used`: the shared slice's anon plus kernel, in GiB. That is the reading the handout line and memguard use. Its
units match memguard's: the 02:11Z warning "9.0 of 10.0" fell on the sampler's 8.97 at 02:11:00Z.

Each window is attributed to whoever runs alone in it:

- **Tier runs.** Taken from the lane's `run` events with `tier: check`, over [end - minutes, end]. The two killed runs write no
  `run` event. Each is taken from the tier's previous run's end to memguard's kill: 01:40:20Z and 08:43:19Z, read from the epoch
  in `~/.claude/memwatch/memguard-history.json`.
- **Lane gate runs.** Taken from the `run` events with a `batch` and from the `beside` events (t0..t1).
- **Trees held.** Taken from each sample's `held`.
- **The tier runner's residency.** Counted where it is the sample's top process.

Each peak is stated over the IDLE FLOOR. The floor is the median of the 888 samples with nothing held, no run, no rustc and the
tier runner not resident: **2.48 GiB** (p10 2.18, p90 2.54). It holds the coordinating claude, the other three containers
(0.45 GiB median) and the kernel.

`pid_top` counts processes by command name only, with no memory for each process, so no pid can be tied to a party. The
attribution is by windows alone.

## The four figures

| party | samples | over the floor, p50 / p90 / p99 / max GiB |
|---|---|---|
| 1. one builder (1 tree held, no run, tier runner not resident) | 605 | 0.18 / 0.75 / **2.07** / 4.56 |
| 2. the tier, its run alone (no tree, no lane gate run) | 102 | 0.12 / 1.06 / 2.93 / **3.29** |
| 2a. the tier runner process itself (RSS when top) | 3,516 | median 1.58, max **1.68** (1.25 at a fresh start) |
| 3. the lane gate, its run alone | 447 | 0.35 / 1.65 / 3.79 / **4.28** |
| 2+3. both runs, no tree held | 102 | 0.75 / 1.93 / 4.14 / **4.18** |

Notes on the table:

- **The builder's 4.56 GiB maximum.** It fell at 2026-12-02T01:58:40Z with 26 rustc and one tree held. That is the cascade after
  the first kill's restart, and the builder's checks could not have caused it alone. The design figure is the slot's wide build,
  2.54 GiB (461 T249), which agrees with this window's p99 of 2.07.
- **The tier's peak is mostly its process.** Its run alone peaks at 3.29 over the floor, and 1.6 of that is the runner process,
  which stays resident between and through runs.

The worst coincident sum was **9.78 GiB at 2026-12-02T08:42:21Z**. Five trees were held, with 20 rustc and 4 cargo. The tier's
check run was in progress (killed at 08:43:19Z), its runner resident at 1.61, and lane-87's gate was running beside its fix-up.
The ten highest samples:

| utc | shared GiB | stall avg10 % | held | rustc | tier run | lane gate run |
|---|---|---|---|---|---|---|
| 12-02 08:42:21 | 9.78 | 2.57 | 5 | 20 | killed 08:43:19 | lane-87 |
| 12-02 08:42:33 | 9.76 | 10.93 | 5 | 20 | killed | lane-87 |
| 12-01 19:27:29 | 9.74 | 1.15 | **3** | 17 | check-556 | lane-72 |
| 12-02 08:43:02 | 9.68 | 16.53 | 5 | 22 | killed | lane-87 |
| 12-02 01:40:18 | 9.53 | 21.41 | 5 | 22 | killed 01:40:20 | - |
| 12-01 22:16:51 | 9.33 | 0.00 | 3 | 20 | check-558 | - |
| 12-02 02:11:00 | 8.97 | 0.20 | 2 | 18 | - | lane-74 |

Both kills share a shape:

- **The bursts.** Shared memory went from about 5.5 to the kill within 86 to 96 s, as rustc rose from 2 to 20-22. At 08:40:55Z
  there were 11 rustc, and at 08:42:21Z there were 20 with 4 cargo. That followed two fresh trees' pre-warms (08:38:45Z and
  08:40:11Z), the tier's run and the lane gate. There are 2 wide slots and 1 small, so at most 3 slotted compiles can run at
  once; the fourth cargo ran outside the slots.
- **The kill point.** The highest sample with no stall (avg10 under 1%) was 9.33 GiB. Memguard killed only above it, at 9.53 to
  9.78 on the sampler, which memguard's own reading gave as 9.0 and 9.3. The design ceiling here is the brief's 9.3.

## Peaks by trees held, against both runners

The table shows shared GiB as p50 / p99 / max. Each cell also gives the count of samples over 8.6 GiB.

| held | neither run | tier run only | lane gate run only | both runs |
|---|---|---|---|---|
| 0 | 2.48 / 3.50 / 4.55 (0) | 2.60 / 5.41 / 5.77 (0) | 2.83 / 6.27 / 6.76 (0) | 3.23 / 6.62 / 6.66 (0) |
| 1 | 2.67 / 4.55 / 7.05 (0) | 3.22 / 5.98 / 6.88 (0) | 2.99 / 6.50 / 6.61 (0) | 3.53 / 7.52 / 7.52 (0) |
| 2 | 3.13 / 6.17 / 7.67 (0) | 4.48 / 6.95 / 7.95 (0) | 3.25 / 8.56 / 8.97 (1) | 4.57 / 7.27 / 7.55 (0) |
| 3 | 3.39 / 6.27 / 7.61 (0) | 4.74 / 7.77 / 9.33 (4) | 3.39 / 5.74 / 6.37 (0) | 4.81 / 8.72 / 9.74 (5) |
| 4 | 3.15 / 5.59 / 6.80 (0) | 4.69 / 6.96 / 8.33 (0) | 3.45 / 4.93 / 4.93 (0) | 4.89 / 7.39 / 8.32 (0) |
| 5 | 3.41 / 7.63 / 7.63 (0) | 4.49 / 8.09 / 9.53 (1) | 4.97 / 8.58 / 8.58 (0) | 4.51 / 9.69 / 9.78 (5) |
| 6 | 4.25 / 8.23 / 8.70 (1) | 3.68 / 6.87 / 7.33 (0) | 4.17 (2 samples) | 3.97 / 7.46 / 7.67 (0) |

Two readings of this table:

- **The cost of a held tree.** Over "neither run", the median rises 2.48 -> 3.41 GiB from 0 to 5 trees held. That is 0.2 to
  0.3 GiB a tree.
- **What sets the peak.** The peak is not monotone in the count: 3 trees reached 9.74 GiB, while 4 reached 8.32 and 6 reached
  7.67. The peak is set by which compiles coincide, not by the count.

## N, three ways

1. **The strict sum of peaks: no N.** The floor plus each runner's own maximum is 2.48 + 3.29 + 4.28 = 10.05 GiB, past 9.3 with
   no builder at all. At p99s it is 9.20, leaving room for none.
2. **The runners as measured together: N = 1.** Both runs with no tree peaked at 4.18 over the floor, which is 6.66 GiB. That
   leaves 2.64 GiB to 9.3, or one builder at the 2.54 wide-build peak (or at its 2.07 p99).
3. **Observed coincident maxima: N = 2.** Counts 0 to 2 never passed 9.3 GiB in any run state: 8.97 was the worst, with the lane
   gate. Count 3 passed it, at 9.74 with both runs, and so did 5, at 9.78.

None of the three supports 3 or more. But the count is a weak lever. Compiles are serialized by the build slots, and a held tree
adds a 0.2 to 0.3 GiB median. Going from 5 to 2 trees takes about 1 GiB off the peak. Each kill burst was 4 GiB of compiles
coinciding past the slots. What would move the peak is the compiles that run outside the slots, filed as T42, and the tier
runner's resident growth from 1.25 to 1.68 GiB, filed as T43.

## The knobs priced

T38's rule takes 0.6 of the 10 GiB cap, which is 6.00 GiB, then subtracts a reserve for each runner: R less the anon its session
holds. The sampler steps the count down on a reading past the line for 180 s.

The table below is computed from the samples. The tier's session is taken to hold its runner's RSS while the runner is top. The
lane's session is taken to hold 0.35 GiB, its run's median over the floor, while a gate runs. Each cell is the share of samples
whose trailing 180 s all read past the line:

| R each, GiB (bytes) | line, both idle | held 2 | held 3 | held 4 | held 5 |
|---|---|---|---|---|---|
| 1.49 (1.6e9, T38) | 3.02 | 25.6% | 30.6% | 22.8% | 32.8% |
| 1.20 | 3.60 | 6.0% | 8.8% | 10.4% | 12.4% |
| **0.90 (0.97e9)** | **4.20** | **0.9%** | **2.1%** | 2.8% | 2.7% |
| 0.60 | 4.80 | 0.2% | 1.1% | 1.1% | 0.8% |
| 0.00 | 6.00 | 0.0% | 0.3% | 0.0% | 0.5% |

What the table says about each knob:

- **`RESERVE_BYTES`.** As T38 set it, the count is past the line about a quarter to a third of the time at 2 to 5 trees. That
  steps the count down toward 1, not just to 2: at N = 2 the line is past 25.6% of the time. At R = 0.97e9 the line, 4.20 GiB
  with both idle, leaves N = 2 or 3 standing; the 0.9% and 2.1% that still step are real compile bursts.
- **`REFUSE_FRAC`.** Keep it at 0.6. Raising it does the same work as lowering R, and it is shared with the handout's refusal.
- **`MEM_LINE_DOWN_S`.** Keep it at 180 s. A kill burst rises from 6 GiB to the kill in 86 to 96 s, so no step-down window can
  catch one. The step is a sustained-load rule, and the line protects only at a handout.

No knob is changed here: the brief's STOP POINT forbids changing a source file. The change is filed as T41.

## What was decided

See the entry "The memory line reserves less than the runners' whole peaks; the count is not the peak's lever" in
`docs/process-decisions.md`.
