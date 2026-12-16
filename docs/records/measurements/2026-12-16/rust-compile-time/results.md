# Rust compile time, measured before any change (477 T655, measured 2026-12-16)

The GM passed along a list of Rust build suggestions from another AI system on 2026-12-16 (489 `request.md`, "Rust build
suggestions from another system"). He said they are suggestions, not directives. This is the measurement the task asked for:
four levers, each priced. No source was changed.

## Method

- **Source.** A `git archive` of pool tree b2's HEAD (`94f9a57539`, staging's tip at the handout), with the tree's
  `rust/Cargo.lock`, unpacked into the scratchpad. Each configuration was its own copy with its own fresh `CARGO_TARGET_DIR`.
  The copy's `.cargo/config.toml` (rust-lld) was kept, so every trial linked the same way.
- **Script.** `bench.sh <config> <toolchain> <workspace opt-level> <steps>` ran each step and appended its wall seconds, exit
  code and the 1-minute load before and after to `results.tsv`. `timings.py` and `units.py` read cargo's `--timings` reports.
  The trial profile set `[profile.dev] opt-level` to 0, 1 or 2 for the workspace's own crates, and added
  `[profile.dev.package."*"] opt-level = 2` so every dependency stayed at 2.
- **Bare cargo.** No make target wraps `cargo --timings` or a second toolchain, so the runs went past `make_only_hooks` with
  `GUARD_EDIT_OK` and a reason.
- **Memory changed the plan.** The machine was shared with 5 builders under a 10 GB memory cap, at load 11 to 79. The first
  trial at `-j 6`, over the 33 process crates, had two of its rustc processes killed by the laptop's memguard at 14:06Z. It was
  stopped and not re-run. The opt-level trials were then run at `-j 2` over one crate set:
  - `l7r_shared`: 103,072 lines, the largest single unit, built on by 34 crates;
  - `l7r_guard`: 82,683 lines;
  - `l7r_gate_reviews`: the slowest test suite (477 T624's `test-speed/results.md`);
  - and the 3 workspace crates these depend on.
  The stable toolchain's first build had its `l7r_guard` rustc killed at 15:30Z. It was resumed at `-j 1`, and cargo kept the
  units that had finished.
- **Load.** It moved more than any lever did. So the test runs and incremental rebuilds were repeated at a quiet moment, load
  11 to 16, at `-j 1`, interleaved (`run-set4`, `run-set5` and the last `inc-*` rows). Those are the figures that compare
  levers. The earlier rows are kept in `results.tsv`.
- **Tests outside the harness.** 2 tests fail every run in every configuration, from the environment, not the code: 1 in
  reviews and 1 in guard. 477 T624 saw the same kind of failure. They take under a second.
- **Map crates.** `l7r_phases` and `l7r_mode_a` hold the map code that 477 T651's map-work switch turns off. They are left out
  of every trial after the baseline. `l7r_browser` and `l7r_embed` are research tooling and stay in. No process crate depends on
  any of the four.

## (1) Baselines

**A clean whole-workspace build** (`cargo build --workspace --timings`, `-j 12`, opt-level 2, load 19 to 35) took 506 s. It ran
278 units with 4,468 s of unit time: 43 workspace units at 3,318 s and the dependencies at 1,149 s. That is throughput-bound:
4,468 s / 12 jobs = 372 s, against a 506 s wall.

**Then `cargo test --workspace --no-run`** on the same target took 711 s more (load 33 to 35). It ran 75 units with 6,477 s of
unit time. All 32 non-test workspace libraries were compiled again, because a test build turns on the `testkit` feature
(451 T325). So a build and a test build of this workspace share only the dependencies.

**The 10 slowest units of the clean build** (seconds; `rmeta` is when its dependents could start):

| unit | s | rmeta s |
|---|---|---|
| l7r_shared | 364.8 | 80.3 |
| l7r_guard | 258.9 | 52.7 |
| l7r_gate_measure | 188.3 | 43.2 |
| l7r_gate_claims | 180.6 | 41.4 |
| l7r_gate_reviews | 154.4 | 27.9 |
| l7r_gate_task | 145.1 | 17.4 |
| l7r_gate_checks | 141.1 | 14.5 |
| l7r_mode_a | 138.9 | 33.2 |
| l7r_gate_rustc | 132.9 | 9.1 |
| l7r_gate_research | 130.5 | 17.3 |

**The critical path.** It runs syn (23 s), serde_derive (45 s) and serde (2 s), then `l7r_shared`. Every workspace crate waits
for `l7r_shared`'s metadata, at 80 s into its 365 s compile. Then it runs `l7r_gate_core` (61 s), `l7r_gate_reviews` (154 s),
`l7r_gate_plan` (116 s), `l7r_gate_cohort` (78 s) and `l7r_gate_measure` (188 s), and last the `l7r-gate` binary's link
(6 s).

The long linear chain is the gate's 8-deep stack, `l7r_shared` to `measure`. But at `-j 12` the cores ran out before the chain
did. In the test build, `l7r_shared`'s test library started at 499 s, 308 s after its inputs were ready, because the job slots
were full.

**Two incremental rebuilds** (`test --no-run` over the crate set after a one-line comment appended to a `lib.rs`; quiet load,
`-j 1`, opt-level 2):
- a leaf crate (`l7r_guard`): 8.6 s;
- the low-level shared crate (`l7r_shared`, rebuilding its 3 dependents in the set): 24.9 s.

The appended line is a comment, so rustc's incremental cache kept most of the code generation. An edit that changes an item
`l7r_shared` exports re-generates every dependent's code, and that costs nearer the clean figures below.

## (2) The workspace's own opt-level: 0 and 1 against 2

The dependencies were at 2 in each trial. These are clean `test --no-run` runs over the crate set at `-j 2`.

| workspace opt-level | clean wall s | workspace unit s | load | incremental leaf / shared s (quiet) | test run s (quiet, 2 runs) |
|---|---|---|---|---|---|
| 2 (today) | 1,149 | 1,784 | 54-44 | 8.6 / 24.9 | 31.0, 31.0 |
| 1 | 1,035 | 1,731 | 25-56 | - | - |
| 0 | 414 | 382 | 70-33 | 9.1 / 32.2 | 60.5, 52.8 |

- **Opt-level 0** cut the crates' own compile time by 79% (1,784 s to 382 s of unit time) and the clean wall by 64%. Each unit
  fell:
  - `l7r_shared` lib (test): 410 s to 125 s;
  - `l7r_guard` lib (test): 395 s to 80 s;
  - `l7r_gate_reviews` lib (test): 193 s to 43 s.

  It did not speed the comment-edit incremental rebuilds (9.1 s and 32.2 s, against 8.6 s and 24.9 s). It roughly doubled
  the tests' run time, 31 s to 53-61 s. By binary:
  - `l7r_shared`: about 9 s to 23-31 s;
  - `l7r_guard`: 13 s to 21.5 s;
  - `l7r_gate_reviews`: about the same, 6-8 s.
- **Opt-level 1** saves nothing worth having: 1,731 s of unit time against 1,784 s. Its test runs were taken only under load
  (76-278 s against opt-level 2's 79-158 s in the same rounds), so they compare to nothing.
- **Not measured.** The lane, land and task crates' tests: 752, 630 and 218 s serial in 477 T624. Opt-level 2 was set on
  2026-11-07 for the map crates' row-seating geometry, which the map-work switch now leaves out. Whether the process crates'
  heavy suites slow at 0 as `l7r_shared`'s did (about 3x) or barely, as reviews' did, was not measured. Most of their time is
  spawned processes (git, scripts), not their own code.

## (3) Latest stable (1.100.1, 2026-11-25) against 1.87.0

- **Build.** The clean `test --no-run` over the set was cut by the memguard kill. Its units that finished both times are within
  the load's noise of 1.87:
  - `l7r_shared` 459 s against 389 s;
  - `l7r_guard` 370 s against 251 s;
  - `l7r_gate_reviews` lib (test) 203 s against 193 s;
  - `l7r_gate_core` 38 s against 35 s.

  1.100.1 was not faster. Its incremental rebuilds at quiet load took 10.4 s and 20.7 s, against 1.87's 8.6 s and 24.9 s,
  also within noise.
- **Tests.** 28.1 s at quiet load, against 31.0 s. A second run took 359 s because one reviews test ran 336 s. 477 T624 found
  that test's wait (480 s once) on 1.87 too, so the toolchain did not cause it.
- **The new lints.**
  - Clippy over the set (`--all-targets`, all lints capped to warnings): 1,308 new warnings on these 6 crates, net of
    duplicates. 1.87 gave 2, both still there under 1.100.1.
  - By occurrence: `assert_is_empty` 1,057, `map_unwrap_or` 163, `cloned_ref_to_slice_refs` 28, `duration_suboptimal_units` 18,
    `manual_assert_eq` 8, 11 others under 7 each.
  - rustc's own: 4 new warnings in `l7r_shared` (`function_casts_as_integer` 2, `suspicious_runtime_symbol_definitions`,
    `unpredictable_function_pointer_comparisons`) and 2 `unused_imports`.
  - The workspace denies `clippy::all` and `pedantic`, so under 1.100.1 every one of these is an error.
- **The linker path.** The pinned `gcc-ld` path in `.cargo/config.toml` names 1.87.0's directory. A move needs that line
  changed, or dropped, since 1.90 links with rust-lld by default.

## (4) The two build.rs files

Neither is a build script. `rust/phases/src/field/build.rs` and `rust/gate/crates/core/src/build.rs` are modules named
`build`. No manifest has a `build =` key, and no `rerun-if` line is anywhere in `rust/`. So no rerun directive is owed. The
dependencies' 26 build scripts (52 units, 64.9 s of unit time in the clean build) run once for each target directory.

## Each lever, its saving against its cost

| lever | measured saving | measured cost | verdict |
|---|---|---|---|
| workspace opt-level 0 (dependencies at 2) | clean test build of the set 1,149 s to 414 s (-64%); crates' unit time -79% | the set's tests 31 s to 53-61 s (about 2x); no incremental gain | the largest lever. Left for a trial over the whole process workspace's tests (filed), not decided here |
| workspace opt-level 1 | unit time -3% (1,784 s to 1,731 s) | under load, tests no faster | declined |
| stable 1.100.1 for 1.87 | none beyond noise (build, incremental, tests) | 1,308 clippy errors on 6 of 35 crates, 4 rustc warnings, the lld path | declined |
| build.rs rerun directives | none: no workspace build script | none | not applicable |
