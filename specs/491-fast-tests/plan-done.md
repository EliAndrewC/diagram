# 491-fast-tests - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-16 -->
### T01 (plan D12: no record line could rank this feature ahead of other features' [perf] and [bugfix] work)

- **Approach**: a feature form `<key> first` in `rust/guard/shared/src/builder_queue/policy.rs` (`Form::First`, `Class::First`):
  `rank_of` puts every task of such a feature at slot 2 - after an owed repair (key 0), `[detection]` (1) and `[blocking]` (2),
  ahead of the record's classes, which move from slots 2, 4.. to 3, 5.. (the slot after bugfix's, a perf task under
  `PERF_OVER_BUGFIX_MIN`, from 2b+3 to 2b+4; no class from 2n+2 to 2n+3), so no other order moves. Its own tasks rank by
  benefit as class perf's (the larger first, an unestimated one last; `PERF_OVER_BUGFIX_MIN` not read for them). `unlisted_of`
  puts the feature forward as `all` is, so its unlisted tasks are offered. The task's `class` is `Some(Class::First)`, so the
  Stop's start-the-next (`set_down_hooks::first_class`, the first classed work) and the departure test (`departs_from`, steps
  1, 1b, 2) read it as class work. `docs/settings/builder-policy.txt` gains the form in its header and the line D12 gives
  verbatim; BUILDER_SCHEDULING_POLICY's card (`rank_order`), why.md and history.md updated (RN-204). Red-first: the two tests
  of `policy/tests/first.rs` on the old code did not compile (`Form::First`, `Class::First` absent: 3 errors, 0 of 2 ran);
  after, `builder_queue::policy` 103 of 103, measured 2026-12-16 (`make rust-test ONLY=`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T01 Approach (checklist part A)

1. **The goal, in the world.** A free builder takes 491's tasks before any other feature's `[perf]`, `[bugfix]` or plain work,
   after an owed repair, `[detection]` and `[blocking]`.
2. **The constraints.** 491 FR-008, SC-006, plan D12; BUILDER_SCHEDULING_POLICY's `policy_record` (only the GM's words set
   the record) and `rank_order`.
3. **Where each comes from.** G: the GM 2026-12-16 in 491's request.md ("that should be our primary focus at the moment";
   "showstopper bug fixes ... always be in the front of the queue"); O: none.
4. **Do they describe the world here?** The record and its one reader are read as written: a class outranks every form, so
   a `<key> all` line stood below every class, measured 2026-12-16 (reading `rank_of` in `policy.rs`).
5. **The order.** First of 491's tasks (D12); before 477 T649, whose measurement class ranks ahead of the form when it lands.
6. **The exits.** Green: `policy/tests/first.rs` - 491's task under `PERF_OVER_BUGFIX_MIN` above another feature's larger-benefit `[perf]` task,
   its `[bugfix]` task and an `all` feature's task, below a repair, a `[detection]` and a `[blocking]` task; every other
   policy test unchanged. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/guard/shared"` green; the repository's record parses
   (`the_repository_s_record_parses`).
10. **Before moving a constant.** n/a: the class slots renumbered with their relative order kept.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A free builder's pick: 491's tasks before other features' larger-benefit `[perf]` and `[bugfix]` tasks.

**Found and left?** none - the measurement class is 477 T649's, filed and open; the form ranks right after `[blocking]`
until it lands (SC-006's "until then"), named in the code's step 1d and history.md's Reopens.

**Performance work?** yes - a `[perf]` task (451 FR-013): it orders the builders' loop toward the test-speed work; no
engine-speed checklist.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-17 -->
### T02 (plan D2 and D3: the first census is taken, not read from the record, and the baseline split is taken once beside it)

- **Approach**: a measurement, no code changed. The record is `docs/records/measurements/2026-12-17/491-runner-run/results.md`,
  measured 2026-12-17 in pool tree b3 on develop `5dcfa00553`.
  - **The census.** Every Rust test ran alone: 42 binaries, 9,566 tests, 1,734 s serial, at load 8 to 38, measured 2026-12-17 (the census, run-binaries.sh). The method is 477
    T624's `run-binaries.sh` and `tests-tsv.sh`, `--test-threads=1`. 83 hook suites ran serially through `suite-cases.sh`.
    `modules.sh` sums the tests by module.
  - **The pick.** Lane `runner::run` is the slowest module, 412 tests and 488.5 s measured 2026-12-17 (the census, run-binaries.sh), so T03 is next (D6).
  - **The order moved.** After it come `sync-with-main` 163.4 s, lane `snapshot` 100.4, `entry-gate` 99.8, rustc `rustc` 88.8,
    `review-gate` 86.5, land `hand_in` 61.1 (D2's 268) and land `file_staged` 55.5, measured 2026-12-17 (the census, run-binaries.sh).
  - **Inside `runner::run`.** T03's group is 129.9 s and T04's 76.1, T05's (the rest of `tests::snapshot`) 52.2 s,
    below T06's `tests::fixup` 64.8 and T07's `tests::stream` 62.0, and T08's rest 103.5 s over 167 tests, measured 2026-12-17 (the census, run-binaries.sh).
  - **The tier's baseline split.** `tier-split.sh` read the `check-tier` Phase lines, 2026-12-15T12Z to 12-17T12Z
    (`WINDOW_D` = 2), with the sampler's mean load beside each step. Test-side: `test` 618.5 min over 760 runs (load 26.2),
    `suite` 535.5 summed or 113.4 merged wall (22.4), `guard-cases` 51.0 (19.3), and build-side 1,087 min, of it `build` 534.1,
    `slot-wait` 283.1 and `tool-build` 266.4, and the runs holding the lane crate 229.3 min (load 28.2), the "before" of
    `runner::run`'s windows, measured 2026-12-17 (tier-split.sh).
  - **Reruns.** Two suites' first runs were tool builds, not tests: `house-style-hooks` waited for a build slot and was cut at
    600 s, and `l7r-gate.1` spent 163 s building `l7r-mode-a`, measured 2026-12-17 (suite-cases.sh); both, and the next four,
    ran again warm, and the census takes the warm figure.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| census and split | n/a: a measurement, no code | n/a | none | n/a |

### T02 Approach (checklist part A)

1. **The goal, in the world.** The session knows which module to begin from a census taken today, and the tier's split before
   any module lands. The GM sees both at his next check-in (US3).
2. **The constraints.** Spec US1 scenario 5, US2 scenarios 1, 3 and 5, and US3 scenario 1; FR-005 and FR-006; plan D2, D3
   and D6.
3. **Where each comes from.** G: the GM's "based on our measurements" (US2). O: this census and the event log.
4. **Do they describe the world here?** They were measured today, on this tree, by the record's method, each figure with its
   load.
5. **The order.** After T01 (landed). Before T03, which this census picks.
6. **The exits.** Green: the record written and named by its decision entry. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `results.md` names the pick, the order, the groups and the split.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing changes for a reader of the map: tooling only.

**Found and left?**
- The order inside `runner::run` moved: T05's group (52.2 s) is now below T06's (64.8 s) and T07's (62.0 s), D2 putting the
  slowest group first, so T05 should follow T07, measured 2026-12-17 (the census, run-binaries.sh). Not a defect: the tasks exist,
  and their `(waits:)` chain and benefit figures are the session's to re-order from the record, told in the report.
- The second module after `runner::run` is now `sync-with-main`, not land `hand_in`. D2's census before each module decides
  that pick. Not a defect: nothing is filed now.

**Performance work?** Yes: a `[perf]` measurement task (451 FR-013). It changes no engine stage, so the engine checklist's
stage questions are n/a.

**Decided by a measurement?** Yes. The pick is lane `runner::run`, and the order after it moved. The entry is "The first census
picks lane `runner::run`; the order after it moved (491 T02 ...)" in `docs/process/process-decisions/part-10.md`, naming
`docs/records/measurements/2026-12-17/491-runner-run/results.md`.

### T02 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** In the tier's tests: lane `runner::run` is 488.5 s of the 1,734 s serial sum, measured 2026-12-17 (the census, run-binaries.sh), and in the tier
   itself the test step is 618.5 min over two days, measured 2026-12-17 (tier-split.sh).
2. **Removes work, or only moves it?** n/a: a measurement.
3. **What do you expect it to save, and why?** n/a. It prices T03 to T08 by group: 129.9, 76.1, 52.2, 64.8, 62.0 and 103.5 s, measured 2026-12-17 (the census, run-binaries.sh).
4. **How does the work grow with the settlement?** n/a: tooling.
5. **What did the before and after show, and under what conditions?** The census, at load 8 to 38. The baseline split at a
   mean load of 14 to 28 by step.
6. **Did any map move, and does it still keep the research?** No map moved.
7. **What was decided, and where is it recorded?** The pick and the moved order, in `process-decisions/part-10.md`, naming
   the record's `results.md`.
<!-- plan-archive: archived 2026-12-18 -->
### T03 (plan D1, D6: lane `runner::run`, the module T02's census picked)

- **Approach**: the seam (`runner/run/seam.rs`: `Action::{Do, End}`, `drive`, the actor's only `if` its own call's failure) and the
  snapshot batch's red step behind it (`runner/run/snapshot/red/step.rs`: `Desc`, `Do`, `Outcome`, `Fin`, the decider `next`, the
  actor `act`), the run's inline chain over `Attempt::Red` in `snapshot.rs` replaced by `red::step::red`, its order unchanged; the
  bisection's readings pure (`prefix`, `lands`, `found`) and called by `red::bisect`. 19 unit tests on descriptions in memory; 10
  real-git tests removed, each mapped (`plan/map-runner-run.tsv`, D4), 2 kept end to end, 40 left for T11 (observed 2026-12-17,
  method: the map's rows counted by status). Figures: the record
  `docs/records/measurements/2026-12-17/491-runner-run/t03-results.md` (observed 2026-12-17; methods there).

### T03 Approach (checklist part A)

1. **The goal, in the world.** The red step's decisions tested without git or `make`; the group's real-git tests fewer.
2. **The constraints.** FR-001 to FR-004, D1 (a struct, not a trait over git; the actor holds no `if` over the repository's
   state), D4 (map, kept tests), D5 (branch coverage, the `PATH` run), behavior unchanged, the crate's 100% line coverage.
3. **Where each comes from.** G: the GM's 491 request. O: T02's census, the red group 51 tests over 100 ms, 129.9 s serial
   (observed 2026-12-17, method: `awk` over T02's `docs/records/measurements/2026-12-17/491-runner-run/tests-over-100ms.tsv` by test path).
4. **Do they describe the world here?** The 215 snapshot tests were green on the new code before any cut, measured 2026-12-17 (`make
   rust-test ONLY="runner::run::tests::snapshot:: runner::run::snapshot::"`). The crate was green after it, 1,261 tests and cover clean,
   measured 2026-12-17 (`make builder-checks CRATE=rust/gate/crates/lane`).
5. **The order.** After T02; before T04 (review, recheck and spent extend the one decider).
6. **The exits.** Green: the checks above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** The coverage run: cutting the 21 tests the decider covers left 61 lines in 9 files unreached - actor arms
   only real git reaches - so 11 came back, the map's `left` rows naming each arm (observed 2026-12-17, method: `make builder-checks
   CRATE=rust/gate/crates/lane`'s cover list, its lines counted).
8. **The budget.** One landing.
9. **Done, measured.** The decider's branches 12 of 12 and the seam's 4 of 4 under the unit tests alone, measured 2026-12-17
   (`cargo llvm-cov --branch --lib` over those tests, the record's command). The 19 unit tests took 0.00 s with no `git` or `make`
   on `PATH`, measured 2026-12-17 (the test binary under `env -i PATH=<an empty directory>`). The 10 removed tests summed 18.9 s of
   the group's 129.9 s serial (observed 2026-12-17, method: `awk` over T02's `docs/records/measurements/2026-12-17/491-runner-run/tests-over-100ms.tsv` by test path). The census after is T10's.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a reader of the map sees: tooling only, no defect fixed; the claim is the lane's run deciding as
    before, its tests faster.

**Decisions not dictated by the task line or plan:**

- The red step's `Desc` holds only `early` (the fix-up owed while the gate ran): what a red is placed on is read after the calls
  that narrow it (`flaky::alone`, `fixup::owed` mutate the red), so it rides the fix-up's outcome (`Outcome::Fixup { at }`) rather
  than a description read before them, which would be stale.
- Composite calls (`Do::Reform`: `candidate::reform` then `review::dropped`) stay one action each, as the run made them together.
- `attribute`'s one file call (`canon`, a path made canonical in `ours`) stays in `attribute.rs`: moving it to the reader changes
  every caller of `attribute::reds` across the crate, beyond the red step - see Found and left.
- Removal held to the crate's coverage: a test that alone reaches an actor arm is left (the map's reason), not cut past the cover
  red.

**Found and left?**
- tests::snapshot::red's 40 tests left real-git: 11 reach actor arms no description reaches, 29 decide outside the red step, the
  map's `left` rows (observed 2026-12-17, method: `make builder-checks`' cover list after the cut, and each left test's decision
  read against `step::next`); D4's `KEPT_E2E` is not yet met for the group. Not fixed here: each arm needs its reading moved to a
  reader or fewer cases reaching it, and the 29 need deciders of their own (the run's forming, hold-out, ejection arms, the end's
  carry), beyond one task's red step. Filed as T11; lands before T10.
- `attribute`'s canonical path read (`attribute.rs` `canon`) is not yet the reader's (m1's "Decider" item). Not fixed here: it
  changes the callers of `attribute::reds` and `static_reds` across the crate, beyond the red step. Filed as T12; lands before T10.

**Performance work?** yes - a `[perf]` task: it makes the checks faster (the lane crate's tests).

**Decided by a measurement?** no - the seam is plan D1's; the record above measures it.

### T03 Performance checklist (docs/process/performance-checklist.md - prompts, never a gate; time is the goal, calls the measure)

1. **Where does the time go?** Real-git scratch worlds: each removed test took 0.68 to 4.81 s serial (observed 2026-12-17,
   method: `awk` over T02's `docs/records/measurements/2026-12-17/491-runner-run/tests-over-100ms.tsv` by test path).
2. **Removes work, or only moves it?** Removes it: the decisions run on structs in memory.
3. **What do you expect it to save, and why?** The 10 removed tests' serial seconds a tier run of the lane crate, 18.9 s
   (observed 2026-12-17, method: `awk` over T02's `docs/records/measurements/2026-12-17/491-runner-run/tests-over-100ms.tsv` by test path).
4. **How does the work grow with the settlement?** n/a (tooling).
5. **What did the before and after show, and under what conditions?** Before: the group's 129.9 s over 51 tests at load 11 to
   17 (observed 2026-12-17, T02's census and its `walls-serial.tsv`). After: the 19 unit tests took 0.00 s, measured 2026-12-17
   (libtest's report). The census after is T10's.
6. **Did any map move, and does it still keep the research?** No map code changed.
7. **What was decided, and where is it recorded?** The record `docs/records/measurements/2026-12-17/491-runner-run/t03-results.md`.

<!-- plan-archive: archived 2026-12-19 -->
### T12 (plan D1: `attribute`'s canonical paths read by a reader)

- **Approach**: the one file call the attribution made (`canon`, `std::fs::canonicalize` of the tree and of each event's clone)
  moved to a reader, `Place::read` (`rust/gate/crates/lane_base/src/place.rs`): the tree as given, its canonical form, and the
  canonical form of each distinct clone the log's Phase lines name. `attribute::reds` and `static_reds` take the `Place` and make no
  file call; every caller reads one after its events and hands it in. Behavior unchanged: a path with no canonical form stays as
  named, as before. Measured: `grep -rnE "std::fs|canonicalize|\.exists\(\)|Command::"` over `attribute.rs` and `attribute/` finds
  nothing (observed 2026-12-18).

### T12 Approach (checklist part A)

1. **The goal, in the world.** A red's attribution tested on descriptions in memory, two spellings of one tree included.
2. **The constraints.** FR-001 and D1 (a struct, not a trait over git; the decider reads nothing), behavior unchanged.
3. **Where each comes from.** G: the GM's 491 request. O: T03's finding that `attribute` makes one file call (its Found and left).
4. **Do they describe the world here?** The call sites were found by one search, `attribute::(static_)?reds\(` over
   `rust/gate/crates/lane*/src` outside tests: 13 of `reds` in 12 files, and 1 of `static_reds`, measured 2026-12-18 (that `grep -rnE`, its lines counted).
5. **The order.** After T03, which split the red step and left this; before T10, the census after.
6. **The exits.** Green: `make builder-checks` over `lane_base`, `lane_batch` and `lane_tier`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests of `lane_base`, `lane_batch` and `lane_tier` that reach the change clean, and the 5 crates built on
   them compiled (observed 2026-12-18, method: `make builder-checks CRATE="rust/gate/crates/lane_base rust/gate/crates/lane_batch
   rust/gate/crates/lane_tier"`). Two tests added: `place::tests` reads a real symlink, a repeated clone and a missing one;
   `attribute::tests::a_red_whose_clone_is_the_tree_by_another_path_is_read_from_the_place_handed_in` uses paths on no disk.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing a reader of the map sees: tooling only, no defect fixed; the claim is the lane attributing a red as before.

**Decisions not dictated by the task line or plan:**

- The reader is a module of its own in `lane_base`, beside `attribute`, not a copy in each caller: the callers are in `lane_batch` and `lane_tier`.
- `Place::read` reads every distinct clone of the Phase lines, before the span and the red are judged (the old code canonicalized
  only lines that passed both, once a line): those judgments stay the decider's.
- A clone the `Place` does not hold is compared as named, the old fallback for a path with no canonical form.
- The callers with no events (a first-pass refusal's text alone) hand `Place::read(tree, &[])`, which reads the tree's form alone.

**Found and left?** none

**Performance work?** no - it moves one file call behind the seam; no check is claimed faster by it.

**Decided by a measurement?** no - the seam is plan D1's.
