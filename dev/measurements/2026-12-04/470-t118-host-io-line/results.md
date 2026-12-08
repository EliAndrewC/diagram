# 470 T118: is the host-io step-down's line a real, important number? (measured 2026-12-04, 2026-12-05 UTC)

The question (470 T118; the GM, 2026-12-05: "see if there's a way to raise builders back up by making sure your disk threshold
is a real and important number and not something misleading or mistaken"). `builders-auto` stepped down 4 -> 3 -> 2 at
01:36Z and 01:46Z and 3 -> 2 at 02:26Z on `host io full avg300 over 5% for 10 min`
(`rust/gate/crates/measure/src/measure/sampler/adjust.rs`: `HOST_DOWN_PCT` 5.0, `HOST_DOWN_S` 600, `HOST_UP_PCT` 3.0,
`HOST_UP_S` 1200, every one a GUESS from 461 T159's stop). The deciding question: does io full above the line make builders
slower, and does stepping builders down lower it?

**The answer.** No on both counts, so the line should not cost builders.

- **Whose io.** It is this container's own: where host avg300 was over 5%, own was 0.93 of it. The GM's other three
  containers read io full avg60 median 0.0 and max 0.4 to 3.4% over the window. The busy-container step
  (`OTHER_IO_FULL60_PCT`) already covers them.
- **What drives it.** The lane's land-tree gate and the correctness tier. Pool builders' checks add little: with them alone live,
  avg10 averaged 0.25%. One look at the bytes (below) found the disk slow at low bandwidth, so pressure rises at modest writes.
- **Builders not slower.** Pool builders' check spans ran at their group's median duration whatever the io (at 0-6 rustc:
  1.00 under 5% avg10, 0.98 at 5% or more). Task minutes did not rise with io: Spearman 0.02 over 170 tasks, and a median of
  9.4 min for tasks averaging over 5% avg300 against 9.3 min under 1%.
- **A step-down does not lower it.** After the 3 sampled step-downs, the builder trees at work stayed level or rose (a step
  only holds back the next handout), and io followed the lane's gate cycles. At 02:38Z, after the last step, avg300 was
  11.9-13.8% with no pool builder at work.

The lever, **filed as 470 T119**: make the host-io step report-only (a `host-io-report-only` knob of the tiers file, shaped like
470 T106's `slot-wait-report-only`), with its owed host steps given back at once. No other line was set from this record,
because no avg300 level in the window (up to 20.0%) predicted slower builders.

## The window and the commands

The sampler's whole history: 2026-12-03T03:43Z to 2026-12-05T02:40Z, 15,154 samples, 43.5 h sampled (gaps over 60 s left out),
10 s median step. That covers 3 of the 4 host-io step-downs; the first, 2026-12-03T02:19Z, comes before the samples start.

    cd /diagram/.git && python3 -I <this dir>/io.py l7r-events l7r-events/samples/mem-samples.1.jsonl \
      l7r-events/samples/mem-samples.jsonl builder-pool.log l7r-lane/lane.jsonl 2026-12-03T03:43:00Z 2026-12-05T02:40:00Z  # -> out.txt
    python3 -I <this dir>/procio.py 1200 2      # -> procio.txt, live, 2026-12-05 from about 02:45Z

`io.py` gives each sample's host io full avg10 the Phase spans (the event logs) live over its last 10 s. Each span takes one
category by clone and make: the land tree's cover steps (`lane cover`), its other steps (`lane gate`), `check-tier`,
`prewarm`, a pool tree's checks (`builder checks`: builder-checks, rust-test, crate-checks and the rest), its `builder-done`,
the coordinator, render-sync, and other. `make sampler-report SINCE=2026-12-03T03:43:00Z` gives the same host-against-own
figures (avg300 host max 20.0%, own max 18.8%, host over own median 0.0, max 1.7 points).

## (1) What drives io full (`out.txt`, item 1)

- **How often it is high.** Host avg300 had a median of 0.08%, a 90th percentile of 1.90%, a 99th of 12.70% and a max of 20.03%.
  It was over 3% for 2.99 h (7.1% of samples), over 5% for 1.69 h (4.0%) and over 10% for 0.73 h (1.7%). There were 11
  episodes over 5%. 9 were 0.4-16 min long; the other 2, 42.7 min (01:18-02:01Z) and 25.5 min (02:14-02:39Z), both came on
  2026-12-05 with the lane gating batch lane-168 and the tier running.
- **With nothing live it is nil.** Over 8,370 samples with no Phase span live, avg10 averaged 0.02%. Each of the 145 samples
  over 20% avg10 had something live.

| category | samples live | avg10 mean live / not | share of the 145 hot samples | alone: samples, avg10 mean, 90th |
|---|---|---|---|---|
| tier check | 2,914 | 3.11 / 0.31 | 89% | 221, 0.68, 1.98 |
| builder checks | 3,976 | 2.06 / 0.41 | 72% | 1,085, **0.25**, 0.58 |
| lane gate (not cover) | 3,220 | 2.43 / 0.42 | 71% | 423, 1.10, 3.39 |
| pre-warm | 1,711 | 2.90 / 0.59 | 44% | 279, 1.59, 3.10 |
| lane cover | 1,513 | 1.61 / 0.76 | 18% | 0 (always beside other land steps) |
| coordinator | 634 | 2.38 / 0.78 | 10% | 32, 1.28, 3.38 |
| render-sync | 144 | 3.78 / 0.82 | 7% | 5, 1.26, 3.47 |
| builder hand-in | 427 | 2.37 / 0.80 | 6% | 43, 1.16, 3.26 |

High io comes from several sources at once. The commonest sets among the hot samples are builder checks + lane gate + tier
(24), the same with pre-warm (16), builder checks + pre-warm + tier (13) and lane gate + pre-warm + tier (13). No single source
is enough. The builders' own checks are the quietest source alone, while the tier and the lane are live in most hot samples.
More builders at work did not raise io: avg10 averaged 0.50 at 0 trees at work, 1.71 at 1, 1.75 at 2, 1.71 at 3 and 0.22 at 4
(no lane cover span live; with one, 1.12, 3.16, 1.72, 2.15 and 0.00).

The cache sweep and the lane's git work (apply, push, worktree moves) write no Phase span, so `io.py` cannot see them. The live
look below books bytes to whatever process wrote them.

**The live look (`procio.txt`, 2026-12-05 about 02:44-03:04Z, 597 looks every 2 s).** For each process, `procio.py` takes the
change in `/proc/<pid>/io` bytes between looks and books it to the process's name and its clone (from its working directory). A
reaped child's whole io moves to its parent, so a vanished child's last-seen counters are taken off its parent's change. The
window was quieter than the episodes: io full avg10 had a median of 0.5% and a max of 28.3%, and 12 looks were over 20%. The
whole window wrote 39.6 GiB (33 MiB/s): b2 17.7 GiB (its builder's checks), the main checkout 8.5 (the coordinator's
`l7r-gate`, 7.3), the tier's tree 6.3, the land tree 3.4 and b1 2.7 (pre-warm). The 12 hot looks wrote only 638 MiB in 24 s
(26 MiB/s): b2's test runner 307, the tier 167 and b1's pre-warm 164. So pressure did not follow bandwidth here: the hot looks
wrote less per second than the window's average. Writes this size are what any compile or test writes, so no single writer is
the cause.

**After the third step (sampler rows, 02:40-03:06Z).** Two trees were held throughout. Avg300 stayed at 12.7-15.7% while only
b1's pre-warm, the tier and the land tree's `done` ran (02:40-02:48Z). It fell to 4.6% by 02:54Z, once that gate and the tier's
check-1028 ended, then to 0.9% by 03:03Z. Over 02:55-03:01Z b2's `crate-checks` ran (lint, test, `cover-build`) at avg10 0.0-0.3%.
The io went with the lane and the tier, not with the builder count.

## (2) Do builders slow as io rises (`out.txt`, item 2)

Each span's duration is divided by the median of its own group: the same make, step, crates and `compiled` flag, with 3 or more
spans and a median of 3 s or more. The spans are then binned by the mean host avg10 over each span.

| host avg10 over the span | pool builders' spans: n, median ratio, p75 | the lane's gate spans | the tier's spans |
|---|---|---|---|
| 0-1% | 1,095, 1.00, 1.40 | 3,849, 1.00, 2.17 | 1,272, 1.00, 1.56 |
| 1-5% | 174, 1.06, 1.63 | 872, 0.98, 2.88 | 370, 0.93, 1.55 |
| 5-10% | 68, 1.00, 1.32 | 208, 0.82, 1.75 | 168, 1.19, 2.28 |
| 10-20% | 40, 0.74, 1.27 | 130, 1.55, 3.04 | 70, 1.01, 2.01 |
| 20-40% | 11, 0.90, 1.34 | 41, 1.18, 1.98 | 15, 1.22, 1.67 |

High io also comes with more compiling, so the table is cut again by concurrent rustc: at 0-6 rustc, pool builders' median
ratio was 1.00 under 5% avg10 and 0.98 at 5% or more (1,202 and 102 spans), and at 6-15 rustc it was 1.21 and 1.02 (63 and 19).
The lane's spans ran 1.00 against 1.21 at 0-6 rustc, and the tier's 0.97 against 1.08 (1.18 against 1.99 at 6-15 rustc, 31 spans).
These are mild slowdowns, and they fall on the lane and the tier, not on builders. Stepping builders down does not lower the io
behind them (3).

**Tasks.** The 170 tasks taken and handed in inside the window, take to done (`builder-pool.log`), by mean host avg300 over the
task:

| mean avg300 over the task | tasks | minutes median | p75 |
|---|---|---|---|
| 0-1% | 97 | 9.3 | 15.6 |
| 1-3% | 37 | 13.0 | 19.2 |
| 3-5% | 11 | 14.1 | 19.0 |
| over 5% | 25 | 9.4 | 11.8 |

Spearman rho between minutes and mean avg300 is 0.02. The 44 tasks that met avg300 over 5% at some sample ran 1-37 min
(`out.txt` lists them). For example, 463 T151 took 8 min at a mean of 16.6% and 470 T117 took 7 min at a mean of 15.2%.

## (3) Does a step-down lower it (`out.txt`, item 3)

| step | avg300 at +0 / +5 / +10 / +20 / +30 / +45 / +60 min | builder trees at work, mean, 10 min before / 10-30 min after |
|---|---|---|
| 2026-12-05T01:36:40Z 4 -> 3 | 13.5 / 16.0 / 16.8 / 9.7 / 7.4 / 12.2 / 10.4 | 0.39 / 1.23 |
| 2026-12-05T01:46:45Z 3 -> 2 | 16.8 / 12.1 / 9.3 / 7.4 / 5.2 / 12.4 / - | 0.96 / 1.19 |
| 2026-12-05T02:26:46Z 3 -> 2 | 13.6 / 12.4 / 10.0 / - | 0.84 / 0.00 (to 02:40Z) |

A step only refuses the next handout, so the trees at work stayed level or rose after the first two steps. Avg300 fell to 5.2 by
02:16Z and rose to 12.4 at 02:31Z, following the lane's next `make done` (lane-168's gate, 02:28-02:37Z, `cover-build`,
`hooks-test` and `suite`). After the third, 02:36-02:40Z, no pool tree was at work (one tree held, this measurement), and avg300
read 9.7-13.8% beside the land tree's `done`, the tier's lint and b1's pre-warm.

## Figures not measured

- The first host-io step-down (2026-12-03T02:19Z) came before the sampler's history, and only its own `figures` remain:
  host avg300 11.85%, own 10.78%.
- Task minutes are uncontrolled for task size; the span ratios are the controlled reading.
- The disk under the host is not this container's to read (no device stats), so why pressure is high at low write bandwidth is
  not known.
