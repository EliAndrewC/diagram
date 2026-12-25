# The workspace at opt-level 0 against 2, over the lane, land and task crates (477 T661, measured 2026-12-16)

477 T655 (`docs/records/measurements/2026-12-16/rust-compile-time/results.md`) priced the workspace's own crates at opt-level 0, every dependency kept at 2. Over
`l7r_shared`, `l7r_guard` and `l7r_gate_reviews` it cut their clean test build by 64% and about doubled their tests. It left
open the lane, land and task crates' suites (752, 630 and 218 s serial in 477 T624), whose time is mostly spawned git. This
trial measures them, and a signature edit of `l7r_shared` rebuilt warm, before `rust/Cargo.toml`'s `[profile.dev]` opt-level
moves. No source was changed.

## Method

- **Source.** A `git archive` of pool tree b6's HEAD (`a448bb5641`, staging's tip at the handout), with the tree's
  `rust/Cargo.lock`. Each configuration was its own copy with its own fresh `CARGO_TARGET_DIR`, on toolchain 1.87.0, linking
  with the copy's rust-lld config.
- **The profiles.** `bench.sh o0|o2` sets `[profile.dev] opt-level` to 0 or 2 and adds `[profile.dev.package."*"] opt-level =
  2`, so every dependency stays at 2 (a no-op at 2, kept so both read alike), as 477 T655's trial did.
- **The set.** `-p l7r_gate_lane -p l7r_gate_land -p l7r_gate_task`, which builds the 22 workspace crates under them and not the
  map crates. Builds at `-j 3`. The machine was shared with 5 other builders under the 10 GB memory cap, at load 9 to 30.
  Memguard killed another session's rustc at 21:50Z, during the opt-level 2 build, but not ours.
- **Tests, serial.** `ser.sh` ran each crate's test binary directly with `--test-threads=1` and libtest's JSON per-test times,
  in 477 T624's environment. The two configurations ran at the same time, one binary each, so both saw the same load (13 to 30).
  `sum.py` compares them test by test (`serial-summary.txt`, every test's pair in `per-test-serial.tsv`).
- **Tests, parallel.** `cargo test` over the set at `--test-threads=4`, four rounds a configuration, run in turn (a, b, c, d),
  each binary's own time in `parallel-binaries.txt`.
- **The signature edit.** `bench.sh <cfg> sig` appends an exported `pub fn t661_probe() -> u32` to `l7r_shared`'s `lib.rs`
  and rebuilds the set's tests warm (`sig-add`). It then changes its return type to `u64` and rebuilds again (`sig-change`).
  Both change `l7r_shared`'s interface, so every crate built on it is rebuilt. No dependent calls the item, so this is the
  smallest change of that kind, not a change to an item the crates use.
- **Bare cargo.** No make target builds another profile into a scratch target, so the runs used cargo directly, as 477 T655's did.
- **Every test passed** in every run (1,206 lane, 858 land, 629 task).

## The clean test build (`test --no-run`, `-j 3`)

| opt-level | wall s | workspace unit s | dependency unit s | load |
|---|---|---|---|---|
| 0 | 159 | 304 | 97 | 9-11 |
| 2 (today) | 792 | 1,975 | 121 | 10-22 |

The crates' own unit time fell 85%, and the slowest units fell most (`units.txt`):
- `l7r_shared`: 236 s to 32 s;
- `l7r_gate_lane` lib (test): 230 s to 43 s;
- `l7r_gate_task` lib (test): 175 s to 33 s;
- `l7r_gate_land` lib (test): 151 s to 27 s.

The opt-level 2 build ran under more load, so the wall's -80% overstates the cut a little. The unit-time cut matches 477 T655's
-79%.

## The tests

**Serial, test by test** (the same moment, the same load):

| crate | tests | sum at 0 s | sum at 2 s | 0 / 2 |
|---|---|---|---|---|
| lane | 1,206 | 586.3 | 575.8 | 1.02 |
| land | 858 | 219.2 | 215.1 | 1.02 |
| task | 629 | 155.1 | 142.6 | 1.09 |

The largest single differences run both ways: a land test 9.2 s at 0 against 0.3 s at 2, and another 0.3 s against 6.7 s. They
are the load, not the code. Unlike `l7r_shared`'s suite (about 3x in 477 T655), these suites spend their time in spawned git and
scripts, which the workspace's opt-level does not touch.

**Parallel** (`--test-threads=4`; each binary's own seconds, land / lane / task):

| round | opt-level 0 | opt-level 2 |
|---|---|---|
| a | 46 / 187 / 66 | 42 / 774 / 28 |
| b | 40 / 139 / 55 | 41 / 124 / 32 |
| c | 46 / 206 / 38 | 160 / 210 / 76 |
| d | 64 / 235 / 28 | 75 / 197 / 76 |
| median | 46 / 197 / 47 | 59 / 204 / 54 |

The rounds swing up to 4x at either level with the load (12 to 30). The medians do not separate the two settings.

At opt-level 2, round a's lane binary took 774 s. Four flow tests (`flow::tests::eject`, three of them, and
`flow::tests::fix`'s hand-in) ran past 60 s together. The same tests take 1.3 s each serially. This is not opt-level's doing,
and it is filed on its own.

## A signature edit of `l7r_shared`, rebuilt warm

| opt-level | add an exported fn: wall s (unit s) | change its signature: wall s (unit s) |
|---|---|---|
| 0 | 75 (132) | 46 (115) |
| 2 | 54 (126) | 58 (148) |

No gain at 0, within the load's noise. It is the same as 477 T655's comment-edit rebuilds: incremental compilation already
reuses most of each dependent's code generation, at either level.

## What it says

At opt-level 0 the process crates' clean test build is about 5x faster, and their unit time is 85% lower. The lane and land
suites run no slower (serial sums 2% over), the task suite's serial sum is 9% over (155 s against 143 s), and the parallel
medians are within the noise. The clean build's 633 s saved outweighs the task suite's 13 s. A warm rebuild after a
signature edit of `l7r_shared` gains nothing. The only measured cost is the tests that are their own code's compute:
`l7r_shared`'s, about 3x in 477 T655 (9 s to 23-31 s), and `l7r_guard`'s, 13 s to 21.5 s. The map crates (`l7r_phases`,
`l7r_mode_a`), which opt-level 2 was set for on 2026-11-07, were not in either trial. A move needs them kept at 2 by their own
`[profile.dev.package.<name>]` entries. The move itself is filed, not made here.
