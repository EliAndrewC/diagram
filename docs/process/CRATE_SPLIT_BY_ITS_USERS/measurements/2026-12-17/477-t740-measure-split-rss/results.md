# The peak rustc memory of l7r_gate_measure and l7r_gate_measure_time after T703's split (477 T740)

Measured 2026-12-17 15:36Z to 15:56Z by 477 T740, on a `git archive` of staging's `a73b19c16a` (T703's split landed as
`707b015822`), with a fresh target and toolchain 1.87.0. It is the figure T703 left open: 477 T664 measured the whole
`l7r_gate_measure` (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/477-t664-crate-peak-rss/results.md`) and projected the two halves by
its fit, and this measures them.

## Method

- `cargo +1.87.0 test -p l7r_gate_measure -p l7r_gate_measure_time --no-run -j 1` (`run.sh`), at the tree's own profile: the
  workspace's crates at `opt-level = 0` (477 T691's `[profile.dev]`), every dependency at 2. No manifest was edited.
- `RUSTC_WORKSPACE_WRAPPER=wrap.sh`, T664's wrapper with its log variables renamed: each workspace rustc runs under
  `/usr/bin/time -v`, and its crate, unit kind (`lib`, or `test` for the `src/lib.rs` harness), maximum resident set (KiB), wall
  seconds and exit code go to `rss.tsv`. Dependencies are not wrapped. The opt column reads `?` because opt-level 0 is cargo's
  default and is not passed to rustc.
- Three passes (`runs.txt`): pass1 a fresh target (785 s); pass2 both crates' `src/lib.rs` touched, an incremental rebuild (176 s);
  pass3-clean the two crates' `target/debug/incremental/l7r_gate_measure*` removed and touched again, a second clean sample (217
  s). The host was loaded: load average 30-56 on 22 cores, 3-5 GB available of 15, other builders compiling beside it.
- Lines counted as T664's `crates.py` counts them ("test" lines in a `tests/` directory or a `tests.rs` / `*_tests.rs` file):
  measure 33,256 (13,594 test), measure_time 34,845 (15,792 test), 68,101 together against T664's 67,830 for the whole crate.
- GB below is GiB of maximum RSS (KiB / 1,048,576).

## Figures

| unit | pass1 (clean) | pass3 (clean) | pass2 (incremental) | T664's fit projection, opt 0 |
|---|---|---|---|---|
| l7r_gate_measure lib | 0.48 GB | 0.48 GB | 0.29 GB | - |
| l7r_gate_measure test harness | 0.60 GB, 100.7 s | 0.63 GB, 73.7 s | 0.40 GB, 66.0 s | 0.58 GB |
| l7r_gate_measure_time lib | 0.43 GB | 0.43 GB | 0.27 GB | - |
| l7r_gate_measure_time test harness | 0.65 GB, 92.2 s | 0.65 GB, 91.9 s | 0.41 GB, 77.7 s | 0.59 GB |

Before the split, at opt-level 0 (T664's opt0 pass): the whole crate's library 0.69 GB and its harness 1.05 GB (1.14 at 2).

## What it shows

1. **The split halved the crate's peak, near the projection.** The largest single rustc of the two crates' test build fell from
   1.05 GB (the whole harness, opt 0) to 0.65 GB (measure_time's harness), 38% lower; measure's harness is 0.60-0.63. The two
   came in 0.02-0.06 GB (4-10%) over T664's opt-0 fit (0.213 GB + 10.9 MB per 1,000 lines), inside its spread: a projection by
   that fit is good to about a tenth.
2. **The total compiled is higher, the peak is what fell.** Run one after the other the two harnesses take 0.60 + 0.65 = 1.25 GB
   in turn, never at once at `-j 1`; at `-j 3` both at once come to 1.25-1.28 GB against the old crate's 1.05 GB alone. The
   extra is the floor (std and the dependency metadata) each crate loads, about 0.2 GB, as T664's point 4 priced.
3. **Beside the builders.** l7r_gate_measure leaves the four crates over 1 GB; three remain (l7r_shared 1.46, l7r_gate_lane
   1.23, l7r_guard 1.06, T664 opt 2). Three rustcs of the largest harnesses at once fall from 3.83 GB to 3.75 GB (T664's opt-2
   figures), l7r_guard (1.06) taking measure's place among the top three - only 0.08 GB, because the next crate is nearly as
   large. The memory lever left is
   l7r_gate_lane's split (477 T739) and l7r_shared's; measure's own further cut is 477 T737's.
4. **An edit's rebuild costs about two-thirds of a clean build's peak.** With the incremental cache warm, a touch of `src/lib.rs`
   rebuilt the two harnesses at 0.40-0.41 GB, 62-64% of their clean peak (pass2). A builder's iteration, most of its rebuilds,
   sits there, not at the clean figure.
5. **Times are not compared.** The harness times (74-101 s) ran at load 30-56, T664's (83 s whole) at 10-21: no build-time
   conclusion is drawn from them.

The figures are two clean samples each on a shared, loaded host; the two agree to 0.03 GB (5%) or better.

## To rerun

`git archive <head> | tar -x -C <W>/src`, set `W` at the top of `run.sh` and in the wrapper's environment, then `run.sh pass1`;
for a second clean sample remove `<W>/target/debug/incremental/l7r_gate_measure*`, touch both crates' `src/lib.rs` and run
`run.sh pass3-clean`.
