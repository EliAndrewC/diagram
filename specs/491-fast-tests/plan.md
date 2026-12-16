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
census picks it (D10). 477 T655's measured compile levers land as their own amendments and tasks as soon as measured, where the
change is small (FR-009), whatever module is in work (D11). The work stops at the GM's word (D12).

## Technical Context

Rust 1.87.0 (pinned by `scripts/container/setup-dev-env.sh`). The `lane` crate (`rust/gate/crates/lane/src/runner/run.rs` and
`runner/run/`, `snapshot.rs` and `snapshot/`) and the `land` crate (`rust/gate/crates/land/src/land/hand_in.rs` and `hand_in/`,
`file_staged.rs` and `file_staged/`); for the suites (D10), `tests/hooks/test-*.sh` and the scripts they test, `scripts/*.sh`
HELD (opened by `make guard-edit FILE=<file> WHY="<reason>"` before a first edit). Tested by `make rust-test CRATE=rust/gate/crates/<crate>` (each crate's lines held at 100%
by its own tests, CONVENTION: `rust/gate/CLAUDE.md`'s bar), `make builder-checks`, `make done`; the census by the record's `run-binaries.sh`, `tests-tsv.sh` and
`suite-cases.sh`. The profiles as they stand: `[profile.dev] opt-level = 2` (`rust/Cargo.toml`), `[profile.test]` inheriting it,
`[profile.tool]` inheriting `release`. Performance bookends: N/A - no generator or engine change; each landing's own before and
after is D3's.

## Constitution Check

- **I, II, III, VII, VIII, IX, XI, XII, XIX**: N/A - no UI, pool content, in-world text, generator, map or placement change.
- **IV. One canonical home**: PASS - each module's decisions live in its decider alone; the actor decides nothing (D1).
- **V. Protecting the GM's writing**: PASS - no task edits request.md; the GM's stop is recorded there by the session (D12).
- **VI. Verify before reporting done**: PASS - each landing measured before and after (D3), its branches shown covered (D5).
- **X. Code discipline**: PASS - red-first where a test is new, `make static`, functions under 100 lines, files under 1,000.
- **XVIII. A guard ships with its test, and that test runs**: PASS - a suite case is removed only where the unit test now
  checking its decision runs in the same tier, mapped (D4, D10); each suite keeps its end-to-end cases.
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
choice: the four Rust modules are planned now, the suites' code read when their turn comes).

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

**D12 - the stop, the rank, and what follows (US3, US4 scenarios 1 and 3, FR-007, FR-008, SC-006).** No figure stops the work;
the session reports each module's record at the GM's check-ins and records his word to stop in request.md, with any module in
work and how far it got (US3 scenario 2); then compilation's amendment is drafted from T655 (US4 scenario 1). The rank (the
session's settlement, 2026-12-16, from the GM's words): every task of this feature ranks ahead of every other feature's work -
its `[perf]`, `[bugfix]` and plain work alike - whatever the task's estimated benefit, until the GM says otherwise (FR-008,
SC-006); his words: "making our tests faster is going to yield such enormous speed up on all of our ability to iterate on
everything, that that should be our primary focus at the moment" and "we might need to spend a considerable amount of time on it,
even at the expense of other priorities" (2026-12-16, "test speed the primary focus"), "right now, the low-hanging fruit or the
biggest intervention is clearly still the unit tests" (2026-12-16, `the stopping point is the GM's`). Two exceptions to FR-008's
"ahead of other features' work" rank ahead of this feature's tasks: (a) the showstoppers - owed lane repairs, `[detection]` and
`[blocking]` - on the GM's words, 2026-12-16, this feature's `request.md` "measurement tasks rank right after
showstoppers": "things designated as, like, showstopper bug fixes or, like, critical errors that we need to correct immediately
should obviously always be in the front of the queue"; `[blocking]` is his "showstopper", and owed lane repairs and `[detection]`
count among the showstoppers by this plan's reading, from that section's note of the policy's order (owed lane repairs,
`[detection]`, `[blocking]`). The second, (b), is the measurement class (477 T649) - FR-008's own after the scheduling policy's measurement
class, on his words in the same section: "I would want measurement tasks to happen as the next priority down, even in advance of
other bug fixes or tooling tasks or process improvements". Until T649 lands the class does not stand, and the form below ranks this
feature's tasks right after `[blocking]` (SC-006's "until then"). `PERF_OVER_BUGFIX_MIN` (5 min/day, a GUESS read 2026-12-16 from `docs/settings/builder-policy.txt`, 461 T248) does not apply to this feature's
tasks: that line ranks within class perf, and this feature's tasks rank ahead of the class.

Within the feature each task is filed `[perf]` (451 FR-013: it makes the checks faster or measures where time goes) with its
`[benefit: <n> min/day, <census>]` - the module's test seconds a tier run times the tier runs a day that held its crate, from the
census that picked it - and, once 477 T659 lands, its `[effort: <n> builder-hours, <source>]`; a measurement task is filed
`KIND=measurement` and ranks in the measurement class. Among this feature's open tasks the order is measured saving per effort
(477 T659; the GM, 2026-12-16, this feature's request "big savings for little effort first, on principle": "big savings for little effort
is inherently a high-priority task"), by benefit alone until T659 lands. The census still picks the module begun (FR-005): a
module's tasks are filed when the census picks it, so saving per effort orders the module's open work against D11's lever tasks
and the feature's other open tasks, never a module ahead of the census's order; within the module D2's group order holds, its
slowest test group first as the parts name it (the plan's reading).

How `docs/settings/builder-policy.txt` reads it: today no line can. The policy ranks a class before any feature's form (the file's
header; `rust/guard/shared/src/builder_queue/policy.rs`), so a `491 all` line would rank this feature after every other feature's
`[perf]` and `[bugfix]` task, and a `[perf]` filing alone ranks by benefit among other features' `[perf]` tasks. So this
feature's first task adds a feature form, `<key> first` (the plan's choice: a feature form, not a class line, keyed by the
feature's number as `all`, `floor` and `share` are): a feature with `first` ranks every one of its tasks after the showstoppers
and class measurement and ahead of class perf, class bugfix and every other feature's form, its own tasks in class perf's order;
tested on a task of this feature whose benefit is under `PERF_OVER_BUGFIX_MIN` ranking above another feature's larger-benefit
`[perf]` task and its `[bugfix]` task, and below a `[blocking]` task and a measurement task; BUILDER_SCHEDULING_POLICY's card, why and history updated
in the same change (RN-204). The file gains, only his words setting it, `491 first note=the GM 2026-12-16: "making our tests
faster is going to yield such enormous speed up on all of our ability to iterate on everything, that that should be our primary
focus at the moment"`. An exception, named for review: until that task lands no route
gives the rank - `make prioritize` (477 T436) puts one task first, ahead of `[detection]`, `[blocking]` and the measurement class
- so this feature's tasks rank where their `[perf]` filing puts them, another feature's larger-benefit `[perf]` task ahead and a
task under `PERF_OVER_BUGFIX_MIN` after class bugfix; the form's task is filed first, so the window is that one task's. The line
stays past the test work's stop (FR-007) while compilation's amendment follows, and the session removes it when the GM says
otherwise (FR-008), his words recorded: a change he directs changes the file.

## Review history

- 2026-12-16, round 1: CHANGES REQUIRED, 3 items (D5 branch coverage measured, fallback; D11 builder clause as he said;
  D12 rank narrowing and line), applied.
- 2026-12-16, round 2: FAITHFUL.
- 2026-12-16, round 3: FAITHFUL.
- 2026-12-16, round 1: CHANGES REQUIRED, 1 item (D2's group order governs within), applied.
- 2026-12-16, round 2: FAITHFUL.
- 2026-12-16, round 3: FAITHFUL.

## Task sections

### T01 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T01 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** <the stage and the loop: its counted operations, `make work-budget` (a hamlet stage) or `make budget-sheets` (a Mode A stage)>
2. **Removes work, or only moves it?** <fewer candidates, a screen, a kept result, an index, an early stop, a better algorithm,
   a loop into C - or an inlining, a merge, a builtin written out: never the goal, only where the time evidence shows a gain>
3. **What do you expect it to save, and why?** <a share of the stage's profiled time>
4. **How does the work grow with the settlement?** <the growth exponent between sizes, and whether this bends it>
5. **What did the before and after show, and under what conditions?** <the counted operations before and after, and any wall
   time with the host's load - evidence, not a pass>
6. **Did any map move, and does it still keep the research?** <`make maps-moved`, the cohort>
7. **What was decided, and where is it recorded?** <adopted, declined, or left for more data: its entry in docs/process/process-decisions.md
   or docs/process/audits/<slug>.md, naming each results file under docs/records/measurements/ - the push refuses one no entry names (451 T320)>

