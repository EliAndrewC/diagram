# 491 T03: lane `runner::run`'s seam and the snapshot batch's red step (measured 2026-12-17)

T03 built plan D1's seam - reader, decider, actor - and put the snapshot batch's red step behind it (`rust/gate/crates/lane/src/
runner/run/seam.rs`, `runner/run/snapshot/red/step.rs`). The red group `tests::snapshot::red` had 52 real-git tests. Ten are
replaced by the decider's unit tests, two are kept end to end, and 40 are left for T11. The map, one row a test, is
`specs/491-fast-tests/plan/map-runner-run.tsv` (plan D4).

## What changed

- **The seam** (`seam::drive`): the decider is asked over the description and the outcomes so far. Each `Action::Do` is done by
  the actor and its outcome pushed, until an `Action::End`. The actor's only `if` is whether its own call failed.
- **The red step** (`step::next(&Desc, &[Outcome]) -> Action`): the run's inline chain over a red attempt, in its own order. That
  order is the hooks-only re-run, the fix-up's own red (then the candidate formed again), the re-check on staging's tip (not where
  the fix-up was owed while the gate ran), the fix-up, the red the fix-up fixed, and last the ejection (placed, else a red review's
  changes, else the bisection). Where a call narrows the red (`flaky::alone`, `fixup::owed`), the outcome carries the red as it then
  stands, and the ejection reads that.
- **The bisection's readings** are pure functions the bisection calls: `step::prefix` (what a prefix's landing says), `step::lands`
  (landed or gated alone) and `step::found` (a red merge, an ejected change, or one it cannot eject).
- Behavior unchanged. Before the cut, all 215 tests under `runner::run::tests::snapshot::` and `runner::run::snapshot::` passed on
  the new code (2026-12-17, `make rust-test ONLY=`). After the cut, `make builder-checks CRATE=rust/gate/crates/lane` was green:
  1,261 tests, cover clean.

## Figures

- **The group's serial seconds.** T02's census (`tests-over-100ms.tsv` here) gives 51 tests over 100 ms, 129.9 s. Method: `awk
  -F'\t' -v p=runner::run::tests::snapshot::red:: 'index($3,p)==1{n++;s+=$5} END{print n, s}' tests-over-100ms.tsv`. The 10
  removed tests summed 18.9 s there (each row's `serial_s` added by name: 3.94, 1.82, 4.81, 2.44, 0.68, 1.04, 1.24, 1.03, 1.10,
  0.79). The 19 unit tests that stand in for them take 0.00 s in libtest's report. The census after the landing is T10's.
- **No `git` or `make` (SC-001).** The 19 unit tests (`runner::run::snapshot::red::step::`, `runner::run::seam::`) were run from
  the lane crate's test binary as built by `make builder-checks`, under `env -i HOME=$HOME PATH=<an empty directory>`, so no `git`,
  `make` or `sh` could be found. Result: 19 passed, 0 failed, finished in 0.00 s.
- **Branch coverage (D5).** No make target runs `cargo llvm-cov --branch`, so it ran directly, with the hook's override naming D5.
  The command, in the lane crate: `RUSTC_BOOTSTRAP=1 CARGO_TARGET_DIR=<a scratch target> cargo llvm-cov --branch --json --lib --
  runner::run::snapshot::red::step:: runner::run::seam::`. Its per-file summary from the unit tests alone:
  - `step.rs`: branches 12 of 12; lines 60 of 99; functions 8 of 11. The lines and functions not reached are the actor (`red`,
    `act`), which the kept and left real-git tests reach.
  - `seam.rs`: branches 4 of 4; lines 39 of 39.

## Why 40 are left (T11)

Removing all 21 tests whose decisions the decider covers made the crate's cover red at 61 lines in 9 files (`make builder-checks`,
2026-12-17). Each of those lines is an actor arm that only a real-git case reaches: the bisection's span, green, gate-lock and
first-pass arms, its red-merge and cannot-eject ends, `recheck::dropped`'s green line, `spec_taken::fixed_later`,
`gm_later::is_row`, `candidate::reform` and `fixed::unblamed`'s line. So 11 came back. The other 29 decide outside the red step:
the step's forming (`quiet`, `main_in_flight`), the run's hold-out and push count, `eject_twice`'s arms, the base's red, `gate`'s
disk floor and the batch end's fix-up carry. They wait for deciders of their own. T11 carries both groups.
