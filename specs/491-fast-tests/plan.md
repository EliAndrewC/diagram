# Implementation Plan: fast tests - the slowest modules first, decided from a description of the repository

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-16 | **Spec**: `spec.md` (FAITHFUL, 2026-12-16 round 3,
09eb550aeb; split at d99771f093, no wording changed)

**Input**: `spec.md` and `spec/01-user-scenarios.md`; `request.md` at 73d0437de5, the spec's four sections and, for D11 alone,
"2026-12-16: optimization by what is built, and the knobs the reviewer tunes" (cited as "by what is built"), written after the
spec's Input. The figures are 477 T624's record, `docs/records/measurements/2026-12-16/test-speed/` ("the record"). This plan
names the spec's ids and quotes the GM only where a decision rests on his words. Tasks come after it (no `tasks.md` yet).

## Summary

Each module the census picks, slowest first by serial seconds (FR-005), is split into three parts: a READER that runs `git` and
reads files into a description of the repository's state, a pure DECIDER that takes the description and the outcomes so far and
returns the next action, and an ACTOR that carries the action out with `git` and `make` and hands its outcome back (D1). The
module's unit tests build descriptions in memory and assert the actions; at most `KEPT_E2E` real-git tests stay, named (D4).
Before the first module, a census and the tier's baseline split are taken (D2, D3). At the record's serial figures the order
begins lane `runner::run`, land `hand_in`, the `sync-with-main` and `review-gate` suites, land `file_staged`, the `land-tooling`
suite and lane `snapshot`; the four Rust modules' seams are D6 to D9, each in its own part, and a suite's section is added when a
census picks it (D10). 477 T655's measured compile levers slot in between modules as their own amendments (D11). The work stops
at the GM's word (D12).

## Technical Context

Rust 1.87.0 (pinned by `scripts/container/setup-dev-env.sh`). The `lane` crate (`rust/gate/crates/lane/src/runner/run.rs` and
`runner/run/`, `snapshot.rs` and `snapshot/`) and the `land` crate (`rust/gate/crates/land/src/land/hand_in.rs` and `hand_in/`,
`file_staged.rs` and `file_staged/`). Tested by `make rust-test CRATE=rust/gate/crates/<crate>` (each crate's lines held at 100%
by its own tests), `make builder-checks`, `make done`; the census by the record's `run-binaries.sh`, `tests-tsv.sh` and
`suite-cases.sh`. The profiles as they stand: `[profile.dev] opt-level = 2` (`rust/Cargo.toml`), `[profile.test]` inheriting it,
`[profile.tool]` inheriting `release`. Performance bookends: N/A - no generator or engine change; each landing's own before and
after is D3's.

## Constitution Check

- **I, II, III, VII, VIII, IX, XI, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - each module's decisions live in its decider alone; the actor decides nothing (D1).
- **V. Protecting the GM's writing**: PASS - no task edits request.md; the GM's stop is recorded there by the session (D12).
- **VI. Verify before reporting done**: PASS - each landing measured before and after (D3), its branches shown covered (D5).
- **X. Code discipline**: PASS - red-first where a test is new, `make static`, functions under 100 lines, files under 1,000.
- **XIII. No known regressions**: PASS - behavior unchanged, every removed test mapped to the test now checking its decision
  (D4); the kept end-to-end tests and the lane's flow test (486) run the real `git` and `make` paths.
- **XIV. Fix defects where you find them**: PASS - each task's "Found and left?".
- **XVI. Do the literal thing**: PASS - each choice the spec left to the plan is named a choice; the knobs are GUESSes.

## Decisions

**D1 - the seam: reader, decider, actor (US1 scenarios 1-2, FR-001).** A module's step becomes a loop: the READER reads the
repository once into the module's description - a plain struct of the branch tips, the commits and what each holds (its tasks,
its delta's files, whether a branch holds it), the refs and files the module reads, and the lines of the logs it reads (the
lane's, the pool's, the event log's Phase lines); the DECIDER, `fn next(&Desc, &[Outcome]) -> Action`, returns what to do; the
ACTOR does it - one `git` or `make` call, a ref moved, a log line appended - and pushes its `Outcome` (the exit code, the output,
the unmerged paths, the tip it read) onto the list, so "what each `make` it runs returned" (US1 scenario 1) is the list. The
loop ends at an `Action::End`. The actor holds no `if` over the repository's state but whether its own call failed, which it
reports as an outcome. A struct, not a trait over git (the spec's design); the precedent is the guard's `lane_log::World`
(`rust/guard/shared/src/lane_log.rs`), from which a hand-in's state is already computed with no git. What another crate
computes - `land`'s `carry::apply`, `branches::advance`, `take_main`, `task`'s `builder_done::found`, `checks`' verdicts - is
read by the reader or run by the actor, its result an outcome; its own tests stay its crate's.

**D2 - the order and its censuses (US1 scenario 5, US2 scenario 5, FR-005).** Before each module is begun, the census is taken by
the record's method over every Rust test binary and every `tests/hooks/test-*.sh` suite, the host's load beside it, under
`docs/records/measurements/<date>/491-census-<n>/`, and the slowest not yet refactored is begun; the first census is taken too,
not read from the record. At the record's serial figures the order is lane `runner::run` 473 s, land `hand_in` 268 s,
`sync-with-main` 235 s, `review-gate` 183 s, land `file_staged` 130 s, `land-tooling` 103 s, lane `snapshot` 92 s - provisional
until each census. The record's parallel table (`runner::run` 325 tests at 1 s or more, 1,048 s) orders nothing: it was taken at
load 50-100 (spec "Why"). Within a module, its slowest test group goes first (the parts name each).

**D3 - each landing's measure (US2, FR-006).** As US2 states it, not restated here: the census's serial seconds; the tier's
test-side minutes over `WINDOW_D` days before and after, over every run and over the runs holding the module's crate; the tier's
step split, test-side beside build-side, each with its load. The baseline split is taken once with the first census. Each
module's record is `docs/records/measurements/<date>/491-<module>/`, with the script that read the event log beside it, and is
reported to the GM at his next check-in (US3 scenario 1). A compile lever landed inside a module's windows is named in its record
(D11).

**D4 - kept end-to-end tests, and the map (US1 scenarios 3-4, FR-003, FR-004, SC-002).** A module's kept real-git tests live in
its own `e2e` test module (`<module>::tests::e2e::`, so libtest's filter `e2e::` selects them), each with a comment naming why
no description stands in for it; at most `KEPT_E2E` (5, the spec's GUESS) a module; they run where the module's tests run today
until the GM rules 477 T647's question. The lane's flow test (`rust/gate/crates/lane/src/flow/tests/`, 486: 18 tests at 100 ms or
more, 14.1 s serial in the record) is no module's and counts toward none. Each module's map - every test it removes against the
unit test or kept test that now checks its decision, and each kept test with its reason - is written by its task into its part
(D6-D9), past the md-size bar a `plan/map-<module>.tsv` beside it, one row a test (the plan's choice: hundreds of rows do not fit
a part). Each part names candidates for its kept tests; its task settles them.

**D5 - branch coverage shown (US1 scenario 2, FR-002, SC-001).** Each module's task runs `cargo llvm-cov --branch` over its
crate with `RUSTC_BOOTSTRAP=1` (as the record ran libtest's unstable flags) and writes the decider's branch figure in its record;
where the 1.87 toolchain's branch coverage does not run, the decider is written one branch a line (a match arm, an `if` body each
its own line) and the crate's line figure, held at 100% by the cover step, shows each branch, the record saying which. SC-001's
`PATH` test: the module's unit tests run once with `git` and `make` absent from `PATH`, the run in its record.

**D6 - lane `runner::run` (first by the record).** Its reader, decider and actor, its groups' order (`tests::snapshot` first,
163 tests, 272.8 s) and its candidate kept tests: [`plan/m1-runner-run.md`](plan/m1-runner-run.md).

**D7 - land `hand_in`.** [`plan/m2-hand-in.md`](plan/m2-hand-in.md).

**D8 - land `file_staged`.** [`plan/m3-file-staged.md`](plan/m3-file-staged.md).

**D9 - lane `snapshot`** (`rust/gate/crates/lane/src/snapshot`, the correctness tier's step). [`plan/m4-snapshot.md`](plan/m4-snapshot.md).

**D10 - the hook suites (US1 scenario 5, its "how a suite is refactored is the plan's").** A suite's slow case builds a git
world and runs a script or a binary against it (the record: "the git-world cost of the Rust tests, in shell"). Where the case
checks a Rust binary's decision, that decision is checked by the binary's module's unit tests on its description (D1) and the
case is removed, mapped as D4 maps a test; where it checks a shell script's (`scripts/sync-with-main.sh`'s route, 770 lines), the
script's decision is moved into a Rust function the script calls, unit-tested so; at most `KEPT_E2E` cases a suite stay, the
hooks run from `develop` so their end-to-end cases run at promotion (RN-194). A suite's own section - its cases, where each
decision goes, its kept cases - is added to this plan by an amendment when a census picks it, before it is begun (the plan's
choice: the four Rust modules are planned now, the suites' code read when their turn comes).

**D11 - compile levers, early where cheap (US4 scenario 2, FR-009).** 477 T655 (open) measures each lever's compile minutes and
peak memory, test builds apart from tool builds: the workspace's own crates' opt-level (2, 1, 0; dependencies kept at 2), the
newest stable toolchain against 1.87, the two `build.rs` files' rerun directives, each crate's rustc peak memory and `-j` per
cargo call. This plan states no saving. When T655 reports, each lever whose saving is measured and whose change is small - a
profile line, a toolchain pin and its new lints, a rerun directive - gets FR-009's amendment and its task, taken before the next
module is begun and never inside a module in work (the plan's choice: a module's before and after then measure the refactor
alone), ahead of the next module by the GM's "worth doing sooner" (the check-ins). The opt-level lever's amendment takes "by
what is built" as its proposal: test builds unoptimized wherever they are built (a builder's, the tier's, the lane gate's), the
tools built from `develop` optimized, a landing on main optimized only when nothing else is in flight - each setting a knob
RN-205 gives the reviewer. As modules land, test run time falls, so an unoptimized test build's slower run costs less; its
amendment reads T655's figures against the latest census. A crate split for peak memory is compilation's later amendment (US4
scenario 1), not an early lever unless measured small.

**D12 - the stop, the rank, and what follows (US3, US4 scenarios 1 and 3, FR-007, FR-008, SC-006).** No figure stops the work;
the session reports each module's record at the GM's check-ins and records his word to stop in request.md, with any module in
work and how far it got (US3 scenario 2); then compilation's amendment is drafted from T655 (US4 scenario 1). The rank: the
scheduling policy's record (`docs/settings/builder-policy.txt`, read by `rust/guard/shared/src/builder_queue/policy.rs`) gains a
class line naming one feature, `class feature 491 note=the GM 2026-12-16: "that should be our primary focus at the moment"`,
ranking that feature's open tasks where the line stands among the class lines - after `class measurement` once 477 T649 adds it,
before `class perf` and `class bugfix`; owed repairs and `[blocking]` stay first, and other features' work is offered when
491 has none workable (the plan's choice: the record's own mechanism, one new line kind; a rank set by tags alone would put other
features' perf and bugfix work first).

## Review history

## Task sections
