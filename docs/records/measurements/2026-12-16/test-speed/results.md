# Every Rust test's own time, workspace-wide (477 T624, measured 2026-12-16)

The GM, 2026-12-16 (477 `request.md`, "test speed"), asked for every test's own time and a proposal: a tier of fast unit tests
under a per-test budget, and the slow tests moved to validation. This is the measurement. No code was changed.

## Method

- **Build.** `make rust-test FRESH=1 REASON="477 T624 per-test timing measurement"` in pool tree b3 at its handout (base
  `staging`'s tip, 2026-12-16 ~15:10Z) built every test binary into `~/.cache/l7r-cargo-target/b3/debug/deps/`. It took 1,063 s,
  with load 16 to 29. All 35 crates were green.
- **Each binary run directly, one at a time** (`run-binaries.sh <out> par|ser`). Each of the 42 test binaries was run with
  libtest's JSON per-test times: `RUSTC_BOOTSTRAP=1 <exe> -Z unstable-options --format json --report-time`. The environment was
  the one `rustc/side.rs` gives a built binary: `CARGO_MANIFEST_DIR`, `CARGO_PKG_NAME`, `CARGO`, `CARGO_TARGET_DIR`, cargo's bin
  dir first on `PATH`, git's fsync off, `MAKELEVEL=1`, stdin `/dev/null`, a fresh `TMPDIR`. Each binary ran from its crate's
  directory, and `walls.tsv` kept its wall time and the 1-minute load before and after it. `tests-tsv.sh` turned the JSON into one
  row a test.
  - **Serial**: `--test-threads=1`, every binary in turn, 15:55Z to 16:44Z, load 6 to 49. The lane crate went past the 900 s
    per-binary cut in that pass, so it was run again alone (`ONLY_BINS=l7r_gate_lane TMO=3600`, 16:54Z to 17:07Z, load 22). The
    figures below use that second run.
  - **Parallel, load 12-29**: libtest's default threads (22, the host's CPUs), 16:44Z to 16:54Z.
  - **Parallel, load 50-100**: the same, 15:40Z to 15:55Z (load 48 to 101), while other builders' builds ran.
- **What differs from `make rust-test`.** The harness puts `TMPDIR` on a tmpfs in a user and mount namespace (`rustc/tmpfs.rs`).
  Here `TMPDIR` was on the overlay disk, because `/dev/shm` is mounted noexec, so a test that runs a written script failed
  there. Outside the harness, 13 tests fail every pass, in a fraction of a second each. Their times are kept and they change no
  figure below: bundle 5 (depiction and quote-verbatim), ci 2 (the "outside make" pair), record 4, reviews 1
  (`prereq::the_cache_failing_or_the_figure_pattern_failing_fails_the_check`) and trials 1. They pass under the harness. A
  test that passes only in the harness's environment is not a defect.
- **Hook suites.** `suite-cases.sh <suite> <out>` runs one suite under `bash -x`. The trace goes to its own descriptor
  (`BASH_XTRACEFD=9`, so no case's captured stderr changes), and each line is stamped `${EPOCHREALTIME}` with its function stack.
  `PARTS_MAX=1` runs the cases serially. Each gap between trace lines is charged to its `case_*` function. A suite whose cases
  are inline is charged by the line of the main script that the time was spent under (`main:<line>`).
  - **Which suites.** All 85 `tests/hooks/test-*.sh` were listed with `ls tests/hooks/test-*.sh`. 82 of them were run, one at a
    time, from 2026-12-16 ~17:20Z to ~18:00Z at load 20 to 30, each with a 600 s cut, which none reached.
  - **The three left out** (`repo-safety-hooks`, `shell-check-hooks`, `source-block-hooks`) are only a `cargo test -p l7r_guard
    --lib <name>`, whose tests the Rust runs above already timed.
  - **Exits.** 9 suites exit non-zero outside `hookrun.sh`'s environment, and their times are kept: set-down, escalation,
    clone-sync, no-poll, coordinator, pool-idle, builder-confine, disk-floor and wake-calls.
- **The correctness tier.** Its `Phase` lines in `/diagram/.git/l7r-events/*.jsonl`, `make=check-tier`, from 2026-12-09T00Z to
  2026-12-16 ~16Z (7.3 days):
  - Each `step=test` line is one crate's run, `t1 - t0`. The lines that share a `t0` are one run's test step, and that step's
    wall is the longest of them.
  - Each `src=hooks step=suite` line is one suite's run.
  - The jq command: `jq -r 'def ep: sub("\\.[0-9]+Z$";"Z")|fromdateiso8601; select(.t0 >= "2026-12-09") | [(.crates|join(",")), ((.t1|ep)-(.t0|ep))] | @tsv'`
    over the lines, which were selected with `grep '"make":"check-tier"' | grep '"step":"test"'`.

## The spread (serial, each test alone)

9,507 tests take 2,790 s summed. Each binary's wall time differs from that sum by its start-up alone (2,803 s summed).

| at least | tests | seconds | share of the 2,790 s |
|---|---|---|---|
| 1 s | 541 | 1,814 | 65% |
| 100 ms | 2,969 | 2,665 | 96% |
| 10 ms | 5,619 | 2,784 | 100% |
| (under 100 ms) | 6,538 | 125 | 4% |

One test is 480 s of the 2,790 (below). Without it, 540 tests at 1 s or more take 1,334 s (58%).

**Contention** is each test's parallel time over its serial time, for the 3,986 tests of at least 50 ms serial:

| parallel run | p50 | p90 | p99 |
|---|---|---|---|
| load 12-29 | 1.09x | 2.11x | 6.55x |
| load 50-100 | 2.09x | 7.97x | 27.96x |

## Each crate

`crates.md` has the whole table, written by `crates-table.sh`. It gives each crate's test count, serial sum, counts at 1 s, 100 ms
and 10 ms (each with its share of the sum), its serial wall, its two parallel walls, and its correctness-tier runs and seconds.
The heaviest are:

| crate | tests | serial s | parallel s (load 12-29) | parallel s (load 50-100) | tier runs | tier s, summed |
|---|---|---|---|---|---|---|
| lane | 1,202 | 752 | 34.7 | 96.8 | 122 | 9,423 |
| land | 852 | 630 | 13.7 | 51.4 | 83 | 3,495 |
| reviews | 345 | 538 | 481.7 | 491.8 | 92 | 30,572 |
| task | 636 | 218 | 10.9 | 19.4 | 112 | 3,703 |
| checks | 523 | 143 | 5.2 | 7.5 | 479 | 4,759 |
| rustc | 332 | 65 | 7.5 | 18.4 | 21 | 292 |
| guard | 1,127 | 56 | 5.7 | 6.5 | 155 | 2,877 |
| guard/shared | 1,279 | 32 | 8.5 | 35.8 | 183 | 2,316 |

The whole workspace, one binary at a time, takes 2,803 s serial. In parallel it takes 599 s at load 12-29, of which reviews is
482 s, and 837 s at load 50-100. Parallel threads cut the lane, land and task crates 20 to 46 times at moderate load. They do not
cut reviews, whose time is one test.

## The 30 slowest (serial)

The cost column was read from each test's body and its fixture. "git world" means a bare origin, a clone and worktrees, built
with `git` subprocesses, and the code under test running real `git` and `make` against a stand-in Makefile.

| s | crate | test | what costs |
|---|---|---|---|
| 480.16 | reviews | wait_reply::tests::a_resumed_agents_earlier_reply_is_owed_until_a_new_one_follows_it | a real timeout: `cli()` waits out `WAIT` (160 s, `wait_reply.rs:24`) three times (`tests.rs:249`) |
| 25.22 | lane | runner::run::tests::fixup::a_gate_slower_than_the_stream_s_first_reading_is_still_read_at_its_end | a real sleep: the stand-in gate's `sleep 6` (`fixup.rs:381`), past `stream::EVERY_S`, in each gate run |
| 18.49 | land | hand_in::tests::a_decisions_only_hand_in_is_refused_at_builder_and_accepted_at_develop_to_main | git world: hand-ins run through the hand-in pipeline |
| 17.58 | land | hand_in::tests::late::a_late_note_the_base_held_keeps_its_mark_across_a_lost_swap_s_carry | git world: a lost swap and its carry |
| 15.70 | pool | cache::tests::a_font_added_regenerates_the_sheets_and_not_the_hamlet | fixture build: several cache runs drawing the stand-in maps, with filesystem-clock waits (`tick`) |
| 11.47 | lane | runner::run::tests::stream::a_test_red_owes_nothing_while_the_gate_runs_and_is_ejected_at_its_end_as_before | git world, with a paced stand-in gate |
| 10.18 | land | file_staged::tests::coverage::a_note_pointing_into_a_held_back_directory_is_held_back_with_it | git world: a filing |
| 9.28 | mode_a | parse::check_fixtures::every_sheet_is_reported_and_every_check_runs_on_it | fixture build: every pool sheet read and checked |
| 8.76 | land | take_main::base::tests::a_clean_merge_through_the_gate_names_nothing_resolved_and_a_missing_main_or_a_refused_checkout_is_refused | git world: merges |
| 8.65 | land | carry::tests::record::a_carry_keeps_the_verdict_on_the_text_the_merged_plan_holds | git world: a carry |
| 8.31 | land | hand_in::tests::direct::a_hand_in_not_tagged_blocking_or_not_tooling_only_never_runs_the_route | git world |
| 8.14 | lane | runner::run::tests::snapshot::review::a_finding_the_fix_up_check_leaves_open_ejects_its_change_and_the_rest_lands | git world: snapshot, fix-up, eject |
| 7.94 | land | hand_in::tests::integrate::past_the_bound_on_lost_swaps_the_work_is_left_uncommitted_on_its_head | git world: swaps up to their bound |
| 7.92 | checks | process_idents::tests::criteria::an_enforcement_reviewer_entry_names_an_agent_with_a_file_and_a_criterion_criteria_md_holds | the filesystem: reads the real tree's process idents and agent files |
| 7.90 | land | eject_revert::tests::untick::two_tasks_of_the_change_ticked_by_one_commit_are_both_unticked | git world: revert |
| 7.14 | land | file_staged::tests::coverage::a_filing_of_the_notes_or_the_ledger_is_checked_and_a_refusal_stops_it | git world |
| 7.12 | rustc | tests::cover::a_workspace_coverage_build_holds_one_wide_slot_at_its_own_jobs | a subprocess and a serial lock: a stand-in cargo under the build slot's `flock` |
| 6.96 | lane | runner::start_tests::a_start_under_a_held_lane_tree_spawns_the_launcher_unbuilt | a subprocess: a launcher spawned under a held lock |
| 6.92 | land | carry::tests::predecessor::a_further_change_past_the_predecessor_is_held_only_where_the_base_holds_its_lines | git world |
| 6.50 | lane | runner::run::tests::snapshot::red::ejected::a_fix_up_that_mends_only_the_ejected_files_is_kept_and_no_carry_is_owed | git world |
| 6.49 | lane | wake::tests::a_wait_whose_line_never_comes_ends_red_at_the_fake_clock_s_ceiling | the filesystem: 1,001 reads of the log before the fake clock's panic |
| 6.28 | lane | runner::start_tests::a_lane_tree_off_origin_main_is_left_as_it_is | git world, a subprocess |
| 6.15 | land | hand_in::tests::a_build_half_of_the_feature_s_last_task_hands_in_with_its_close_still_to_come | git world |
| 6.09 | land | eject_revert::tests::untick::an_untick_that_cannot_write_stops_the_eject_and_moves_nothing | git world |
| 6.07 | mode_a | pool_sweep::the_pages_and_the_country_shrine_are_drawn_end_to_end | fixture build: two sheets drawn end to end |
| 5.86 | land | hand_in::tests::since_base::a_two_commit_tree_hands_in_every_commit_since_its_base | git world |
| 5.58 | lane | runner::run::tests::snapshot::red::busy_gate::a_prefix_whose_landing_and_gate_the_gate_lock_refused_waits_its_holder_out_and_only_the_bad_change_is_ejected | git world and a serial lock (the gate lock) |
| 5.57 | land | file_staged::tests::committed::files_already_committed_are_said_and_the_clone_s_head_is_filed | git world |
| 5.43 | lane | runner::run::tests::snapshot::review::a_red_review_s_gated_attempt_asks_the_first_pass_before_its_fix_up_is_owed | git world |
| 5.26 | lane | runner::run::tests::snapshot::red::a_prefix_the_first_pass_holds_is_gated_alone_not_read_red_and_the_bad_change_is_ejected | git world |

Every test at 100 ms or more, with its two parallel times, is in `tests-over-100ms.tsv`. Grouped by module, the tests at 1 s or
more come mostly from git worlds:

| module | tests at 1 s or more | seconds |
|---|---|---|
| lane `runner::run` | 325 | 1,048 |
| land `file_staged` | 74 | 371 |
| land `hand_in` | 113 | 348 |
| lane `snapshot` | 96 | 343 |

Those figures are from the parallel run at load 50-100, where contention lifts more tests over 1 s.

## The hook suites

At the correctness tier, 2,453 suite runs took 38,569 s summed. The suites run several at once, so this sum is not the tier's
wall time. The heaviest by sum:

| suite | runs | s summed | mean s |
|---|---|---|---|
| sync-with-main.sh | 94 | 6,573 | 69.9 |
| l7r-guard.sh | 92 | 3,674 | 39.9 |
| parts.sh.3 | 68 | 2,595 | 38.2 |
| make-only-hooks.sh | 79 | 2,463 | 31.2 |
| review-gate.sh | 67 | 2,447 | 36.5 |
| land-tooling.sh | 67 | 2,354 | 35.1 |

Every case of the 82 suites was timed serially. `suites.tsv` has one row a suite: its exit, its wall, its counts at 1 s, 100 ms and
10 ms, and its slowest case. `suite-<name>.tsv` has the four heaviest suites case by case.

- **Totals.** The 82 suites take 1,205 s serial over 8,475 cases.
  - 172 cases take 1 s or more: 856 s, 72% of the 1,190 s charged to cases.
  - 977 cases take 100 ms or more: 1,071 s, 90%.
  - 3,662 cases take 10 ms or more.
- **What `main:<line>` means.** A suite whose cases are inline is charged by its main-script lines. That line's time can be the
  suite's setup: l7r-gate.1's `main:282` (41.6 s), set-down's `main:180` (33.3 s) and pair's `main:49` (27.3 s) are each one
  line. Neither a builder nor a guard build is told apart from a case there.

The heaviest, from `suites.tsv`:

| suite | serial wall | cases | at 1 s or more | at 100 ms or more | slowest |
|---|---|---|---|---|---|
| sync-with-main | 234.6 s (65.7 s with its parts in parallel) | 69 | 41 | 48 | case_11d 20.4 s, case_11c 12.9 s, case_23 12.9 s |
| review-gate | 182.9 s | 26 | 7 | 7 | case_3 58.9 s, case_1 52.1 s, case_5 46.2 s |
| land-tooling | 102.6 s | 217 | 38 | 86 | main:157 5.0 s |
| entry-gate | 70.7 s | 16 | 3 | 3 | case_answers 31.1 s |
| l7r-guard | 48.8 s | 395 | 16 | 73 | main:328 3.7 s |
| l7r-gate.1 | 47.9 s | 224 | 1 | 12 | main:282 41.6 s |
| l7r-gate.3 | 45.8 s | 30 | 4 | 4 | main:40 34.9 s |
| set-down-hooks | 35.5 s | 147 | 1 | 1 | main:180 33.3 s |
| closing-checks | 33.8 s | 274 | 11 | 52 | main:335 1.6 s |
| pair-hooks | 29.1 s | 95 | 1 | 6 | main:49 27.3 s |

The slow cases build git repositories and run the guard or gate binaries against them: the git-world cost of the Rust tests,
in shell. Three suites (`repo-safety-hooks.sh`, `shell-check-hooks.sh`, `source-block-hooks.sh`) only run `cargo test -p
l7r_guard --lib <name>`. That re-runs guard tests of 0.13 s, 0.12 s and 0.004 s (`guards::case_tables::*`, serial), which
`rust/guard`'s own run already holds. Their 42 runs (24 at the tier, 18 at `make done`) took 1,198 s in a week, about 2.7
minutes a day, nearly all of it a cargo build and a slot wait.

## Which run the correctness tier runs

`check-tier-checks` is `rust-changed hooks-changed`. `make rust-changed` runs `l7r-gate rust test --own develop`: only the crates
whose own files changed since the merge base, never the crates built on them. Each crate runs whole, its binaries in parallel. Over
the 7.3 days:

- **Test steps.** 1,053 test steps took 52,136 s of wall time. The 94 that held reviews took 31,110 s (mean 331 s). The 959
  without reviews took 21,026 s (mean 22 s, p50 12 s, p90 53 s, max 244 s).
- **reviews.** Its own tier runs took p50 486 s. That is the one 480 s test.
- **lane.** Its tier runs took p50 65 s and p90 124 s.
- **checks.** The tier ran it most often, 479 times, at 9.9 s each.

The tier ran every crate here at least twice: all 35 crates appear in its lines.

## Levers, priced and filed

- **T635**: the reviews test waits out the real 160 s `WAIT` three times. Fixing it saves about 480 s of each tier run that holds
  reviews: 94 runs, a mean of 331 s against 22 s without it, so about 66 minutes a day of tier wall time.
- **T642**: the lane test's stand-in gate sleeps a real 6 s, and the test takes 25 s serial. It is the lane crate's longest test,
  in a crate the tier ran 122 times. Priced at 5 minutes a day (GUESS: the saving in the lane crate's parallel wall is not
  measured).
- **T647**: the proposal below. Priced at about 40 minutes a day: what is left of the tier's 21,026 s of test steps without
  reviews, 48 minutes a day, after the fast tests' own time, and before any hook-suite saving.
- **Not filed: the three hook suites that re-run guard tests.** They cost about 2.7 minutes a day, under the 5-minute level at
  which a lever is filed here. Dropping them would also take away the `make hooks-test` companion of three guards.

## The proposal: a fast unit-test tier

- **Fast means under 100 ms serial.** The line is drawn from the spread above: 6,538 of 9,507 tests (69%) run under 100 ms
  serial and take 125 s together, 4% of the 2,790 s. The 2,969 at 100 ms or more take 96%. 100 ms is feature 449's FR-008 bar (449 T169,
  `make test-times`), so it is not a new number. Membership is decided by the serial measurement (this record's method, quiet
  host), never by a tier run's times. A tier run cannot judge it because of contention.
- **The tier's ceiling is 1 s a test.** The correctness tier runs only the fast tests, crates in parallel as now. It holds each
  fast test to 1 s in its own run: ten times its class's bar. That covers the measured contention at load 12-29 (p99 6.6x) and
  the p90 at load 50-100 (8.0x), but not that load's p99 (28x). A fast test over the ceiling is reported by name, not failed,
  and a test over it twice in a week is re-measured serially and moved to the slow kind if it is slow. This follows the
  performance rule that time is never a gate. (GUESS: the 1 s ceiling and the twice-a-week rule are knobs.)
- **Slow tests move to validation.** They run where the full gate already runs (`make land`, the validation tier). The git-world
  tests are 2,969 tests, 2,665 s serial. Most of the lane, land and task crates go there; most of the guard and guard/shared
  crates stay.
- **What it costs.** A slow test's red is met at validation, by an ejection, not at promotion. Today the promotion's test step
  catches it before develop moves. The GM's ruling on that trade is owed before T647 builds.
- **What it saves.** Today the tier's test step takes a mean of 22 s and a p90 of 53 s without reviews. Under the 1 s ceiling
  and libtest's parallel threads, a fast-only crate run should take a few seconds. The largest fast sets are serial sums of
  seconds: guard 1,032 tests in 19.8 s, guard/shared 1,223 in 16.1 s, lane 507 in 13.2 s, task 210 in 8.9 s, all before 22
  threads divide them. (GUESS: not measured on the tier itself.)

## Files

- `run-binaries.sh`, `tests-tsv.sh`, `suite-cases.sh`, `crates-table.sh`: the commands. They are written for tree b3's target
  directory and a scratch directory. A repeat belongs in a `measure` subcommand (T647's tooling).
- `walls-serial.tsv`, `walls-parallel-load-12-29.tsv`, `walls-parallel-load-50-100.tsv`: each binary's crate, exit, wall and
  loads before and after.
- `tests-over-100ms.tsv`: every test at 100 ms or more serial, with its two parallel times.
- `crates.md`: the per-crate table.
- `suites.tsv`: every timed hook suite, a row each. `suite-*.tsv`: the four heaviest suites, case by case.
