# Does any cargo still run outside the compiler token pool after 497 T54? (497 T69, 2026-12-20)

Load this file when: you are judging whether every real cargo joins the machine's compiler token pool
(`rust/gate/crates/rustc/src/rustc/slot/pool.rs`, `scripts/hooks/lib/build-slot.sh`), or reading 497 T54's falsifier in
`docs/process/audits/build-slot/part-3.md`.

## The answer

Yes. 128 samples over the pool's count since 497 T54 reached main, in three runs and three single samples; one run is named.

| window (UTC) | samples over the bar | rustc at most | whose |
|---|---|---|---|
| 09:02:03 to 09:03:07 | 6 over 8 | 11 | not named (6 pool trees held, the lane at work) |
| 10:25:32, 11:01:14, 12:39:36 | 3 over 8 | 9 | not named, single samples |
| 21:48:37 to 22:45:50 | 110 over 9 | 12 | not named: before 497 T26's build began; filed as 499 T53 |
| 22:45:50 to 22:48:51 (still running) | 9 over 9 | 13 | 497 T26's crate-split measurement, seen live; filed as 499 T52 |

The bar is 8 rustc until 497 T96's ninth token (`token-quick`, a quick build's first alone) reached develop and the builders' trees,
2026-12-20T13:20:44Z, and 9 after it. From 13:20:44Z to 21:48:37Z no sample held more than 9.

## The samples

`mem-samples.1.jsonl` and `mem-samples.jsonl` from 2026-12-20T08:27:06Z (497 T54's commit, `8b2d990881`) to 22:48:51Z: 4,807 samples,
14.4 h of the day the task line asks. The day is not over, but it cannot turn the answer: one run over the bar falsifies T54.

| rustc | 0-8 | 9 | 10 | 11 | 12 | 13 |
|---|---|---|---|---|---|---|
| samples | 4,579 | 104 | 26 | 39 | 57 | 2 |

Over 8, by UTC hour: 09h 6, 10h 1, 11h 1, 12h 1, 13h 21, 14h 35, 15h 14, 16h 3, 21h 17, 22h 129. Over 9: 09h 5, 21h 12, 22h 107.
Before 13:20:44Z 9 samples held over 8: the 09:02 run and single 9s at 10:25:32, 11:01:14 and 12:39:36 (no ninth token yet).
`make sampler-report SINCE=2026-12-20T08:27:06Z` gives the same count, 4,804 samples then, and rustc max 13.

## The live look

`look.sh` (beside this file) walks each `rustc` to its `cargo` and reads the jobserver `CARGO_MAKEFLAGS` named it: a fifo under
`~/.cache/l7r-build-slots/` is the pool's (POOL), anything else is not (OUT). Three looks, 22:47:57Z, 22:50:05Z and 22:50:53Z
(`looks.txt`):

- POOL: every rustc of the lane's `land` cargo, the builders' `b3`, `b4` and `b5` cargo, each on its own `jobserver-<pid>-<n>` fifo
  (the fifo is per call, the tokens shared: `pool.rs`).
- OUT, in each look: 1 to 3 rustc of `cargo test --no-run -j 3 -p l7r_guard -p l7r_guard_run_state -p l7r_guard_session -p
  l7r_guard_tree_rules`, target `/tmp/497-t26-build/target`, jobserver `8,9` (a pipe, cargo's own), each rustc under `/usr/bin/time`.
  Its cargo was started by `l7r-gate measure crate-split build --work /tmp/497-t26-build ... --cargo /home/agent/.cargo/bin/cargo`
  from `/diagram/.worktrees/b6`, the tool 497 T26 is building, run by T26's builder. The first look held 11 rustc: 7 POOL, 3 OUT, one
  gone before it was read.
- No rustc with no jobserver at all.

## What could not be measured

The 21:48 and 09:02 runs ended before any look. A sample holds a count; `holds.jsonl` holds the pool's own holds alone, so a cargo
outside the pool leaves no line in either. No other scratch target directory under `/tmp` was written in 21:48 to 22:45Z, and 497 T26
took its tree at 22:24:35Z (`builder-pool.log`), so the 21:48 run is not T26's crate-split build. 499 T53 has the sampler name such a
cargo at the sample.

## How far to trust it

The rustc count is the sampler's (`pgrep`-like, by process name): a `rustc -vV` probe counts too, but lives under a second and cannot
make a run of minutes. The bar's change at 13:20:44Z is develop's commit time of T96, not the hour each tree took it.
