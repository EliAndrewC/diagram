# 491 T10: after lane `runner::run`'s refactor (measured 2026-12-26)

The refactor's last part, T09, reached `develop` at 2026-12-26T10:43:34Z (95d77596dc). This record holds the census's serial seconds again
and the correctness tier's minutes. **The two days after that landing had not passed when it was taken**, so the tier's figures are an interim:
the two days that END at the landing, with every part landed before them but T09, T13 and T14 (the last hours of them). F491.T82 holds the true after window, readable from
2026-12-28T10:43:34Z. No code was changed.

## What it shows

- **The module's tests, one at a time: 488.5 s before, 319.5 s now** (middle of three rounds: 319.5, 403.3, 266.3). The host was busier now
  (1-minute load 37 to 104, against 11 to 17), so on a like host the fall is probably larger; that was not measured.
- **About half of what is left is the same 34 whole-run tests run a second time** by `lane_batch` (`tests::whole_run`). Each test counted
  once, the module takes 164.5 s (middle of 122.1, 246.9, 164.5).
- **The rest is 29 real-git tests** that plan D4 does not keep. S1354 holds 12 of them and S1903 17, each naming the second run too.
- **The tier's tests are no longer its bottleneck; its builds are.** In the interim two days a test step was running for 222 minutes and
  a build-side step for 1,771. Before, it was 572 (test-side, suites and guard cases included) and 958.

## The serial seconds

Method: the two test binaries `l7r_gate_lane_batch-7d482621c1ae9143` and `l7r_gate_lane_snapshot-fb49421e82bf8593`, built by the correctness
tier at 05:46 EST, copied and run as `run-binaries.sh` runs one (`--test-threads=1`, `--report-time`, the same environment), three rounds by
turns, 2026-12-26T10:55Z to 11:12Z, from pool tree light1 on 95d77596dc. Another builder timed `lane_snapshot` for part of round 1.
`t10-serial.py` sums them; `t10-serial.tsv` holds each round, its load and its processor time. No test failed.

| group | tests | round 1, s | round 2, s | round 3, s |
|---|---|---|---|---|
| `lane_batch` `run::`, its own | 316 | 5.6 | 1.2 | 3.3 |
| `lane_snapshot` `run::`, outside `run::tests` | 266 | 18.9 | 37.2 | 15.3 |
| `lane_snapshot` `run::tests`, the whole-run tests | 34 | 97.6 | 208.5 | 145.9 |
| `lane_batch` `tests::whole_run`, the same again | 34 | 197.3 | 156.4 | 101.7 |
| **the module** | 650 | 319.5 | 403.3 | 266.3 |
| before (T02, load 11 to 17) | 412 | 488.5 | | |

- **Processor time** of the two binaries: 151, 154 and 171 s. T02 kept none, so there is no before.
- The before ran at opt-level 2, the after at 0 (477 T691, below).

## The tier's minutes

Method: `t10-tier.py` and `t10-sides.py` over the check tier's `Phase` lines, read 2026-12-26 ~11:00Z. T02's `tier-split.sh` still prints
its own before to the digit, but cannot be used after 2026-12-23: a run now writes one `test` line a crate, their start times a
millisecond apart, and it counts one run several times. So both windows are counted again here. A run is a stretch of `test` lines that overlap; a wall
is overlapping lines merged. A promotion waits on these steps; whether any other work waited was not measured.

| | before: 12-15T12Z to 12-17T12Z | interim: 12-24T10:43Z to 12-26T10:43Z |
|---|---|---|
| all runs with tests | 240 | 536 |
| their test wall, minutes | 458.7 | 222.3 |
| median run, s | 19.0 | 11.3 |
| runs holding the module's crates | 83 | 43 |
| their test wall, minutes | 364.0 | 43.7 |
| median, s | 132.4 | 55.5 |
| the holding crates' own lines, minutes summed | 109.9 | 39.7 |
| the module's crates in one run, median s | 72.3 | 36.1 |
| 1-minute load over all runs (over the holding ones) | 26.2 (28.2), T02's | 59.5 (70.3) |
| test-side wall, all steps | 572.0 | 222.3 |
| build-side wall, all steps | 957.5 | 1,771.2 |

- **`make how-sure`** on the module's crates' seconds in each run (83 and 43 runs, 10 s named beforehand as what would matter): BETTER, 36.2 s
  less, anything from 25.7 to 53.1.
- **The cases are not alike.** Before, the lane was one crate; 494 T35 split it into seven on 2026-12-18, so the before's line holds the whole
  lane's tests and the after's only this module's two crates. The 36 s is not the refactor's alone. The serial table is the like comparison.
- **The fall over all runs is not this module's alone either.** The census follow-ups T27 to T72 landed from 12-21 to 12-25, and since
  2026-12-21 the tier runs `rust-changed` alone: no hook suite (113 minutes of wall before) and no guard cases.
- **By day**: `t10-tier.tsv`. From 12-17 to 12-25 the test wall ran from 64 to 247 minutes a day, following the load as much as the work.
- **Since the landing**: 3 runs by 11:02Z, one of them holding the module's crates, 27.9 s. Too few to say anything.

## Compile levers inside the windows (plan D11)

- **Between them**: opt-level 0 for the workspace's own crates (477 T691, 2026-12-17T16:15Z), and the split of the lane crate (494 T35).
- **In the interim window**, by landing time: the shared compiler cache (S1527, S1572), a promotion's own compiler places (S1716), promotion's
  cheap checks first (525 T02), source files put back without a rebuild (S1277), and the guard's shared crates compiled once (S1867). The build-side figure holds all of these, so it
  measures none of them.

## The next module

D2's next pick is settled already: 491 T24's census of 2026-12-21 filed every test of 100 ms or more as T25 and T27 to T72, so no census picks one here.

## Files

`t10-tier.py`, `t10-tier.tsv`, `t10-sides.py`, `t10-sides.tsv`, `t10-serial.py`, `t10-serial.tsv`.
