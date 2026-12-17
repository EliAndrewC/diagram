# Each workspace crate's peak rustc memory (477 T664)

Measured 2026-12-16 21:47Z to 2026-12-17 ~01:40Z by 477 T664, on a `git archive` of HEAD `a448bb5641` (the whole repository,
since three crates `include_str!` files outside `rust/`), with a fresh target and toolchain 1.87.0. This is the part of 477 T655
that its builder did not measure: its report has no peak RSS. It is wanted by the GM's words in `specs/491-fast-tests/request.md`
("saving RAM is our biggest bottleneck ... any Rust changes which make compiling take less RAM would be huge"), and by 477 T676
(a reserved build slot's memory) and T678 (a builder's coverage build's memory).

## Method

- `cargo +1.87.0 test --workspace --no-run -j 1`, once with the workspace's own crates at `opt-level = 2` (the tree's
  `[profile.dev]`) and once at `0`. Every dependency was held at 2 by an added `[profile.dev.package."*"]`, so the two configs
  share their dependency builds (`run.sh`). At `-j 1` one rustc runs at a time, which fits beside the builders under the 10 GB
  cap: memwatch warned at 9.1-9.2 GB at 21:47-21:50Z, and memguard killed another session's rustc then, not this run's.
- `RUSTC_WORKSPACE_WRAPPER=wrap.sh` runs each workspace rustc under `/usr/bin/time -v`. It logs the crate, the unit kind (lib,
  or `test` for a `--test` harness), the opt-level, the maximum resident set (KiB), the wall seconds, the exit code and, from
  the second pass on, the source file (`rss.tsv`). Dependencies are not wrapped.
- Opt-level 2 ran twice. The first pass (2,337 s) stopped at `l7r_embed`, whose `include_str!` of
  `scripts/container/onnxruntime.pin` lay outside the copied `rust/`. The rest of the repository was then extracted beside it,
  and the second pass (6,608 s, load 8.8-10.3) rebuilt every library and built every test harness. A library's opt-2 peak is
  the larger of its two samples, which differed by at most 0.10 GB (l7r_gate_measure 0.75 against 0.65, 13%; l7r_shared 0.85
  against 0.77; l7r_gate_task 0.48 against 0.41, 16%). The opt-0 pass took 1,099 s (load 10.3-20.7); six of its libraries were built before the stop and kept.
- `crates.py` counts each crate's lines of Rust (its own directory, nested crates excluded; "test LOC" is files under a `tests/`
  directory or named `tests.rs` / `*_tests.rs`) and its workspace dependents (transitive, normal dependencies), from `cargo
  metadata --no-deps` (`crates.tsv`). `rank.py` joins the two into the table below (`ranked.tsv`).
- To rerun: `git archive HEAD | tar -x -C <W>`, `cargo metadata --format-version 1 --no-deps > <W>/meta.json` in `<W>/rust`,
  add the `[profile.dev.package."*"] opt-level = 2` table, then `run.sh 2; run.sh 0`, `python3 -I crates.py <W>` and
  `python3 -I rank.py <W>` (`W` is set at the top of `run.sh` and `wrap.sh`).

## The crates ranked by peak (GB = GiB of max RSS; "test" is the crate's `src/lib.rs` test harness)

| crate | LOC | test LOC | dependents | lib GB o2 | test GB o2 | test s o2 | lib GB o0 | test GB o0 | test s o0 |
|---|---|---|---|---|---|---|---|---|---|
| l7r_shared | 102,886 | 44,680 | 31 | 0.85 | 1.46 | 428.70 | 0.82 | 1.41 | 89.30 |
| l7r_gate_lane | 83,059 | 49,811 | 1 | 0.57 | 1.23 | 336.60 | 0.55 | 1.13 | 113.40 |
| l7r_gate_measure | 67,830 | 29,293 | 3 | 0.75 | 1.14 | 475.00 | 0.69 | 1.05 | 83.10 |
| l7r_guard | 82,706 | 42,006 | 0 | 0.61 | 1.06 | 319.20 | 0.55 | 0.99 | 60.70 |
| l7r_gate_task | 51,123 | 27,566 | 3 | 0.48 | 0.82 | 158.90 | 0.42 | 0.72 | 42.40 |
| l7r_mode_a | 41,725 | 6,513 | 0 | 0.61 | 0.79 | 194.80 | 0.57 | 0.75 | 41.40 |
| l7r_gate_land | 53,893 | 31,552 | 2 | 0.42 | 0.79 | 148.60 | 0.41 | 0.76 | 56.90 |
| l7r_gate_checks | 34,301 | 14,988 | 3 | 0.44 | 0.63 | 122.90 | 0.39 | 0.57 | 38.90 |
| l7r_gate_reviews | 30,033 | 13,450 | 13 | 0.40 | 0.58 | 143.80 | 0.36 | 0.52 | 23.20 |
| l7r_gate_plan | 24,891 | 13,110 | 10 | 0.35 | 0.55 | 148.80 | 0.33 | 0.48 | 22.00 |
| l7r_gate_rustc | 26,752 | 13,603 | 2 | 0.37 | 0.53 | 137.00 | 0.33 | 0.49 | 23.20 |
| l7r_gate_claims | 22,469 | 9,470 | 7 | 0.37 | 0.51 | 147.30 | 0.34 | 0.46 | 21.70 |
| l7r_gate_research | 18,399 | 5,077 | 19 | 0.36 | 0.44 | 103.70 | 0.33 | 0.40 | 16.90 |
| l7r_gate_trials | 15,114 | 5,927 | 6 | 0.32 | 0.40 | 89.00 | 0.29 | 0.36 | 13.80 |
| l7r_gate | 886 | 153 | 0 | 0.16 | 0.40 | 5.70 | 0.19 | 0.68 | 6.30 |
| l7r_phases | 20,255 | 4,395 | 0 | 0.28 | 0.37 | 46.60 | 0.27 | 0.35 | 14.10 |
| l7r_gate_owed | 12,374 | 4,829 | 12 | 0.31 | 0.36 | 78.10 | 0.27 | 0.33 | 16.10 |
| l7r_gate_record | 8,776 | 3,850 | 1 | 0.27 | 0.33 | 50.90 | 0.26 | 0.30 | 10.70 |
| l7r_gate_arbiter | 8,027 | 3,981 | 4 | 0.24 | 0.31 | 40.20 | 0.22 | 0.30 | 7.80 |
| l7r_gate_bundle | 8,590 | 3,377 | 6 | 0.26 | 0.31 | 43.90 | 0.24 | 0.27 | 8.90 |
| l7r_gate_core | 8,218 | 2,220 | 28 | 0.25 | 0.31 | 49.00 | 0.23 | 0.28 | 7.50 |
| l7r_gate_cohort | 5,895 | 2,404 | 6 | 0.24 | 0.29 | 44.70 | 0.23 | 0.27 | 5.30 |
| l7r_gate_pages | 6,593 | 3,063 | 2 | 0.24 | 0.29 | 44.50 | 0.22 | 0.26 | 7.20 |
| l7r_gate_archive | 6,820 | 2,952 | 4 | 0.23 | 0.28 | 25.10 | 0.21 | 0.26 | 6.80 |
| l7r_gate_uncited | 5,750 | 2,266 | 2 | 0.23 | 0.27 | 24.40 | 0.21 | 0.25 | 7.60 |
| l7r_embed | 1,178 | 402 | 0 | 0.26 | 0.27 | 34.50 | 0.25 | 0.25 | 5.90 |
| l7r_gate_diffrun | 4,301 | 1,888 | 1 | 0.23 | 0.27 | 27.50 | 0.21 | 0.25 | 5.30 |
| l7r_gate_registry | 4,371 | 1,215 | 14 | 0.22 | 0.25 | 25.00 | 0.20 | 0.23 | 7.10 |
| l7r_gate_downloads | 3,856 | 1,602 | 8 | 0.22 | 0.25 | 20.80 | 0.20 | 0.22 | 3.70 |
| l7r_gate_semantic | 3,372 | 1,185 | 2 | 0.22 | 0.25 | 17.10 | 0.20 | 0.23 | 6.70 |
| l7r_gate_pool | 5,390 | 1,992 | 17 | 0.21 | 0.25 | 26.70 | 0.20 | 0.23 | 5.60 |
| l7r_gate_tree | 4,320 | 2,082 | 14 | 0.21 | 0.24 | 25.10 | 0.19 | 0.22 | 5.10 |
| l7r_browser | 3,563 | 1,225 | 0 | 0.18 | 0.23 | 15.80 | 0.18 | 0.20 | 6.20 |
| l7r_gate_author | 2,139 | 901 | 1 | 0.19 | 0.21 | 10.30 | 0.18 | 0.19 | 3.00 |
| l7r_gate_ci | 1,876 | 844 | 3 | 0.18 | 0.21 | 9.30 | 0.18 | 0.27 | 3.00 |

## What it shows

1. **The peak is the test harness, and it is linear in the crate's size.** Over the 35 crates, the opt-2 test harness's peak
   fits 0.217 GB + 11.8 MB per 1,000 lines (r² 0.975). The library alone fits 0.204 GB + 5.9 MB per 1,000 lines (r² 0.895). A
   test build compiles both, the harness last, so the harness is the crate's peak. Only four crates pass 1 GB: l7r_shared
   1.46, l7r_gate_lane 1.23, l7r_gate_measure 1.14 and l7r_guard 1.06. The next are task 0.82, mode_a 0.79, land 0.79 and checks 0.63; the
   other 27 stay under 0.6.
2. **Opt-level is a time lever, not a memory one.** At opt-level 0 the harness peaks were 3-10% lower (l7r_shared 1.41 against
   1.46, lane 1.13 against 1.23), and the opt-0 fit is 0.213 GB + 10.9 MB per 1,000 lines. Their times were 3.0-8.4x shorter, the 886-line facade `l7r_gate` aside (the
   test-harness fit: 10.6 s + 4.17 s per 1,000 lines at 2, 0.7 s + 0.98 s at 0). The memory is the front end's (parsing, type
   checking, the crate's own items), which opt-level does not touch. This bears on 477 T661's opt-level 0 trial: memory neither
   argues for it nor against it.
3. **A split lowers a crate's peak roughly by the share of lines it moves out.** By the fit (a projection, not measured), each
   half of a two-way split by lines would peak at about: l7r_shared 0.85, l7r_gate_lane 0.73, l7r_gate_measure 0.73, l7r_guard
   0.57, l7r_gate_task 0.51 and l7r_gate_land 0.47 GB. A three-way split of the first four would peak at 0.41-0.65. Below about
   0.6 GB the 0.2 GB floor (std, serde and the dependency metadata every crate loads) is a third or more of a crate's peak, so
   splitting the 27 crates already under 0.6 saves little.
4. **What each split costs.** Every new crate adds its own library and harness compile: the floor's 0.2 GB while it runs, and
   the fit's 10.6 s of fixed time at opt-level 2. It also adds a manifest, a `testkit` feature line (`checks`'
   `guard_deps/feature_sets.rs`), its own 100% coverage, and an index row. The four over 1 GB differ in reach:
   - `l7r_gate_lane` (83k lines, half of them tests): 1 dependent (the `l7r-gate` binary). The cheapest split: no other crate's
     imports move.
   - `l7r_gate_measure` (68k): 3 dependents. Cheap in imports; its seams were not surveyed here.
   - `l7r_guard` (83k): no dependents (the `l7r-guard` binary's library). Cheap in imports, but its guards run in one fixed
     order from `guards()`, so a split crate must keep that order and the shared hook protocol in `l7r_shared`.
   - `l7r_shared` (103k): 31 dependents, every crate of the workspace but itself and three (phases, browser, embed), and the critical path's gate (T655: its rmeta
     at 80 s gates every crate). Its split costs the most in imports. It also gains the most beyond memory: a change to one half
     rebuilds only that half's dependents. A facade crate re-exporting both halves would keep the paths but lose that gain.
5. **What the peaks mean beside the builders.** T628 caps every build at `-j 3`. Three rustcs of the four largest harnesses at
   once reach 3.4-3.9 GB (1.46 + 1.23 + 1.14 = 3.83). Any three of the 27 crates under 0.6 come to at most 1.66 GB (0.58 + 0.55 + 0.53). A
   third, reserved slot (T676) adds up to 1.46 GB at its worst (l7r_shared's harness) and 0.6 GB for most crates. One anomaly:
   the `l7r_gate` facade crate's harness peaked at 0.68 GB at opt-level 0 against 0.40 at 2, from 886 lines. It is not
   explained here and is small beside the four.

The figures are single samples on a shared machine. A peak's spread is shown by the libraries' two opt-2 samples (at most 0.10
GB, 9-16% at the widest). The ranking held under both opt-levels, except that l7r_gate_land and l7r_mode_a swapped at 0.79.
