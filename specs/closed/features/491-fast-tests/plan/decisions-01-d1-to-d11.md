<!-- Part 1 of specs/491-fast-tests/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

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
the module's record directory (D3), and the slowest not yet refactored is begun; the first census is taken too,
not read from the record. At the record's serial figures the order is lane `runner::run` 473 s, land `hand_in` 268 s,
`sync-with-main` 235 s, `review-gate` 183 s, land `file_staged` 130 s, `land-tooling` 103 s, lane `snapshot` 92 s
(observed 2026-12-16, method: a module's `awk -F'\t' -v p=<module path>:: 'index($2,p)==1{s+=$3} END{print s}' \
docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv`, the suites' `cut -f1,3 docs/records/measurements/2026-12-16/test-speed/suites.tsv`) -
provisional until each census. The record's parallel table (`runner::run` 325 tests at 1 s or more, 1,048 s,
observed 2026-12-16, method: `awk -F'\t' 'index($2,"runner::run::")==1 && $5>=1{n++;s+=$5} END{print n, s}' \
docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv`) orders nothing: it was taken at
load 50-100 (spec "Why"). Within a module, its slowest test group goes first (the parts name each).

**D3 - each landing's measure (US2, FR-006).** As US2 states it, not restated here: the census's serial seconds; the tier's
test-side minutes over `WINDOW_D` days before and after, over every run and over the runs holding the module's crate; the tier's
step split, test-side beside build-side, each with its load. Each module's record is one directory,
`docs/records/measurements/<date>/491-<module>/`, holding the census that picked it, its before, its after and its splits, with
the scripts that read the event log beside them (US2 scenarios 3 and 5's "same record directory"); the baseline split, taken
once with the first census, is in the first module's. Each is reported to the GM at his next check-in (US3 scenario 1). A compile lever landed inside a module's windows is named in its record
(D11).

**D4 - kept end-to-end tests, and the map (US1 scenarios 3-4, FR-003, FR-004, SC-002).** A module's kept real-git tests live in
its own `e2e` test module (`<module>::tests::e2e::`, so libtest's filter `e2e::` selects them), each with a comment naming why
no description stands in for it; at most `KEPT_E2E` (5, the spec's GUESS) a module; they run where the module's tests run today
until the GM rules 477 T647's question. The lane's flow test (`rust/gate/crates/lane/src/flow/tests/`, 486: 18 tests at 100 ms or
more, 14.1 s serial in the record, observed 2026-12-16, method: `awk -F'\t' -v p=flow::tests:: 'index($2,p)==1{n++;s+=$3}
END{print n, s}' docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv`) is no module's and counts toward none. Each module's map - every test it removes against the
unit test or kept test that now checks its decision, and each kept test with its reason - is written by its task into its part
(D6-D9), past the md-size bar a `plan/map-<module>.tsv` beside it, one row a test (the plan's choice: hundreds of rows do not fit
a part). Each part names candidates for its kept tests; its task settles them.

**D5 - branch coverage shown (US1 scenario 2, FR-002, SC-001).** Each module's task runs `cargo llvm-cov --branch` over its
crate with `RUSTC_BOOTSTRAP=1` (as the record ran libtest's unstable flags) and writes the decider's branch figure in its record.
The 1.87.0 toolchain measures branches so (observed 2026-12-16 by spec-fidelity's round 2 on a scratch file, method:
`RUSTC_BOOTSTRAP=1 rustc -C instrument-coverage -Zcoverage-options=branch`, then `llvm-cov report --show-branch-summary`: lines
100%, branches 3 of 6 missed), and a line figure is no stand-in for it - the false arm of an `if` with no `else` and each
short-circuit arm of `a && b` have no line of their own. Where `cargo llvm-cov --branch` does not run, the task passes the same
flag through `RUSTFLAGS`, or stops and says so. SC-001's `PATH` test: the module's unit tests run once with `git` and `make` absent from `PATH`, the run in its record.

**D6 - lane `runner::run` (first by the record).** Its reader, decider and actor, its groups' order (`tests::snapshot` first,
163 tests, 272.8 s, observed 2026-12-16, method: `awk -F'\t' -v p=runner::run::tests::snapshot:: 'index($2,p)==1{n++;s+=$3}
END{print n, s}' docs/records/measurements/2026-12-16/test-speed/tests-over-100ms.tsv`) and its candidate kept tests: [`plan/m1-runner-run.md`](plan/m1-runner-run.md).

**D7 - land `hand_in`.** [`plan/m2-hand-in.md`](plan/m2-hand-in.md).

**D8 - land `file_staged`.** [`plan/m3-file-staged.md`](plan/m3-file-staged.md).

**D9 - lane `snapshot`** (`rust/gate/crates/lane/src/snapshot`, the correctness tier's step). [`plan/m4-snapshot.md`](plan/m4-snapshot.md).

**D10 - the hook suites (US1 scenario 5, its "how a suite is refactored is the plan's").** A suite's slow case builds a git
world and runs a script or a binary against it (the record: "the git-world cost of the Rust tests, in shell"). Where the case
checks a Rust binary's decision, that decision is checked by the binary's module's unit tests on its description (D1) and the
case is removed, mapped as D4 maps a test; where it checks a shell script's (`scripts/sync-with-main.sh`'s route, 770 lines,
observed 2026-12-16, method: `wc -l scripts/sync-with-main.sh`), the script's decision is moved into a Rust function the
script calls, unit-tested so; a few cases a suite stay end to end (GUESS: at most 5, the plan's number, the spec's `KEPT_E2E`
being a Rust module's), run where they run today until the GM rules where they run (477 T647's question).
A suite's own section - its cases, where each decision goes, its kept cases - is added to this plan by an amendment when a census picks it, before it is begun (the plan's
choice: the Rust modules of D6 to D9 are planned now, the suites' code read when their turn comes).

*Note, 2026-12-26 (the close; spec FR-005)*: no census picked a suite before the GM's word to stop, so none was refactored and no
suite's section is added here. S1933 holds the suites, from a new census of its own.

**D11 - compile levers, early where cheap (US4 scenario 2, FR-009).** 477 T655 (open) measures each lever's compile minutes and
peak memory, test builds apart from tool builds: the workspace's own crates' opt-level (2, 1, 0; dependencies kept at 2), the
newest stable toolchain against 1.87, the two `build.rs` files' rerun directives (observed 2026-12-16, method:
`git ls-files | grep -c '/build\.rs$'`), each crate's rustc peak memory and `-j` per
cargo call. This plan states no saving. When T655 reports, each lever whose saving is measured and whose change is small - a
profile line, a toolchain pin and its new lints, a rerun directive - gets FR-009's amendment and its task at once (T655's "a measured
win becomes its own small task at once"; the GM's "worth doing sooner", the check-ins), whatever module is in work - a module's
record names a lever landed inside its windows (D3). A lever's saving may be compile minutes or peak memory (the GM: "saving
RAM is our biggest bottleneck", by what is built). The opt-level lever's amendment takes "by
what is built" as its proposal: nothing a builder compiles optimized, its own tool builds included (the GM, 2026-12-16: "if we are
compiling in a builder, then we should probably just not need any optimization whatsoever because the builder is compiling a
version that it and only it will ever run"), test builds unoptimized wherever else they are built (the tier's, the lane gate's),
the hooks compiled on `develop` optimized (the GM: "hooks that are compiled on the develop branch are the actual hooks
that we use in the project"), a landing on main optimized only when nothing else is in flight - each setting a knob
RN-205 gives the reviewer. As modules land, test run time falls, so an unoptimized test build's slower run costs less; its
amendment reads T655's figures against the latest census. A crate split for peak memory is compilation's later amendment (US4
scenario 1), not an early lever unless measured small.

*Note, 2026-12-26 (the close; spec FR-009)*: compile levers have left the feature. 477 T655 reported and is done; no lever gets an
amendment or a task here any more, and compilation's later amendment is not written. The standalone tasks FR-008 names hold what is
open.

