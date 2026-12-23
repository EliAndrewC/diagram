# 519-lane-builder-followups-12 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T06 (516 T03 took the step that asked it out of `make builder-checks`; nothing asks it since)

- **Approach**: delete `l7r-gate rust test --dependents` whole, under `rust/gate/crates/rustc/src/rustc/`: `dependents.rs` and its tests,
  its words in `words.rs` (it becomes a usage error, exit 2), its arm in `reaching.rs`'s `routed`, the refusal of a nested one in
  `rustc.rs`, and the run's own filters for each crate (`World::each`, `only.rs`'s `only_of`), which only it filled. Read on 2026-12-23
  with `git grep` over the tree: no make target, script or crate asks it; a guard suite's stub still expects it (below).
- **What stays, and where it moves**: `test --reaching` used three of its helpers. `named_of` goes to `reaching.rs`, `base_of` to
  `start.rs`, `first_three` to `only.rs`. In `kept/reach.rs` the closure stays for `own`, with `reached`, `Reached`, the list of
  dependents and the switch that left test modules out deleted. A name still crosses from one crate to another there, because
  `--reaching` starts from a changed crate that a named one builds on.
- **The joined builds** (`kept/joined.rs`) stay for the runs that use them: a `check`, and any `test` on the critical path (the
  promotion's). A dependents' run goes out of `joins` alone.
- **A fault met in what stays, fixed here**: `own` seeds every crate of the run with the changed functions by module and name, not by
  crate, so a change of `held` at one crate's root also starts at another crate's own `held` at its root, and runs tests the change does
  not reach. The deleted run did not do this to a dependent. The cause is that `changed_in` returns one set for all crates; it will keep
  one for each. A changed item (a type, a constant) has no such identity in the scan, is matched by its word, and stays as it is: it can
  only run more tests. The other maps of `closed` (`passed`, `passed_by`, `reach`) are each crate's own already.
- **The tests**: those of the closure (which name crosses, what a changed line names) are kept and ask `own` over the crates of their fixture, each fixture edit of another crate committed before the change. Those of the deleted run go. Of the joined builds'
  tests, the promotion's and the `check`'s stay, and the one for a fresh run joining nothing is asked of a promotion's run.
- **A red already on `staging`, fixed here**: `tests/hooks/test-makefile-layout.sh` still expects `rust test --dependents` of `make
  builder-checks` (3 cases red of 57, measured 2026-12-23 (the suite run by hand on 444ba2d41a)). Its cases expect the steps left, and the one that a
  test's red does not stop the step after it asks for the lint too, since no other step follows the tests now.
- **Documents**: comments that name the deleted run, `rust/gate/crates/rustc/CLAUDE.md`, the deleted test file's entry in
  `COVERAGE_FLOOR_FULL/ident.json`, and a line in `docs/process/audits/builder-dependents-tests.md` saying the command is gone. Dated
  records of what was measured (`build-slot/part-6.md`, `docs/settings/builder-steps.json`) keep its name.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T06 Approach (checklist part A)

1. **The goal, in the world.** No code stands for a run that nothing asks; `test --reaching` and the promotion's joined builds do what they did.
2. **The constraints.** The task line: keep what `test --reaching` and the promotion's joined builds use.
3. **Where each comes from.** G: the GM's words of 2026-11-29 and 2026-12-23, as `docs/process/audits/builder-dependents-tests.md` quotes them; O: 516 T03's measurement there.
4. **Do they describe the world here?** Yes: 516 T03 (444ba2d41a) and 516 T19 (dbf2cac65d) are both on `staging`, read with `git log` on 2026-12-23.
5. **The order.** After both of those; before nothing.
6. **The exits.** Green: `make builder-checks CRATE=rust/gate/crates/rustc` and the Makefile suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `git grep` finds `--dependents` only in dated records, and both checks of item 6 are green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The seeding fault runs tests a change does not reach, in a builder's every check of several crates; the suite's is a red at the full gate.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-23 -->
<!-- plan-archive: archived 2026-12-23 -->
### T07 repair r700 (the test that a push row's place is let go read a lock a neighboring test's child still held)

- **Approach**: the correctness tier's snapshot check-3759 failed on `a_row_in_process_holds_its_place_while_its_check_runs` (`rust/gate/crates/cohort/src/push/tests.rs`),
  at its last assertion: the place is free once the row has ended. T07's own code stands as it was built and reviewed; only tests change.
- **The cause**: the ask after the row had no wait. The place is an `flock`, let go when its file is closed everywhere. The crate's tests run on threads of one process and
  start children; a child forked while the place was held has a copy of its file until its own program starts, so the lock reads held for that moment after the row dropped it.
  In use it costs nothing: a call that waits for a place looks again each second.
- **The fix**: the ask after the row waits up to 10 seconds for the place, and a place never let go still fails it. The ask made inside the row keeps no wait, since there the place must be
  held. The wait and its reason are those of `freed` in `rust/gate/crates/reviews/src/reviews/tier_review/tests.rs`, which met the same fault.
- **The other sites**: `git grep` over the test files for a lock asked with no wait (`flock_within` with 0.0, `flock` with `-n`) finds two more that ask for a lock this process has just dropped, and
  both take the same wait here: `free` in `rust/gate/crates/land_filing/src/file_staged/tests/locked.rs`, and the last assertion on the brief's lock in
  `rust/gate/crates/lane_dispatch/src/dispatch/run/tests.rs`. The others take a lock nobody held before, let it go by an explicit unlock, which frees it for every copy, or expect it held.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the wait after the row | the test itself, red in check-3759 and in this tree before the change | n/a | none | n/a |

### T07 repair r700 Approach (checklist part A)

1. **The goal, in the world.** T07 lands, and no later batch is thrown out by this test while the code under it is right.
2. **The constraints.** The test still catches a place never let go, and a row's check that runs with none held.
3. **Where each comes from.** O: the gate's output of check-3759, and the same red in this tree.
4. **Do they describe the world here?** Yes: this crate's own test run.
5. **The order.** After T07, whose test it mends.
6. **The exits.** Green: the tests of every crate touched pass. Red: a place still held after 10 seconds is a real leak, and the cause above is wrong.
7. **The search smell.** None.
8. **The budget.** One hand-in.
9. **Done, measured.** The tests of every crate touched are green.
10. **Before moving a constant.** None moved; the 10 seconds is a test's backstop, taken from `freed`.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The red was seen twice at the same assertion.

**Found and left?** none

**Performance work?** no - a test's wait.

**Decided by a measurement?** no - the cause is read from the red and the code.
### T07 (the push checks build the record in the hand-in's own process and hold none of 511 T93's places)

- **Approach**: the push row `record` (`rust/gate/crates/cohort/src/push.rs`) calls the record's build in process, so no `record` command runs and nothing
  takes one of the record's places. Three changes, one of them the fix and two what it needs:
  1. `run_row` asks for a place before every row it runs in process and holds it to the row's end. It asks by the row's command form
     (`record check record`), so `HEAVY` in `rust/gate/crates/record/src/record/places.rs` still decides alone what is heavy: the glossary's row and the make
     page's ask and get none. The caller hands the function in (`held_in_push`), since `cohort` builds on no `record` crate and the crates of the landing build on `cohort`.
  2. The longest wait: a landing's call, told no `L7R_DELTA_BASE`, ends its wait at 15 minutes (900 s, a GUESS, `PUSH_MOST`) and runs with no place, saying so;
     a hand-in's, told its base, waits with no end. It is the rule and the figure of `scripts/gates/entry-gate.sh`. A wait the call names itself stands.
  3. `scripts/gates/l7r-gate.sh` names the places' directory for `push-checks` too; without it no place is held.
- **The cause**: a place is taken where a command is dispatched, and this build is reached by a function call. The other callers of the check
  (`git grep` for `memo::cli`, `memo::preset`, `site::check` and `record_owed::`, observed 2026-12-23, method: every caller outside the tests read) are the `record` command itself,
  which holds one, and the glossary's row, which is light. The push's rows run as commands (`record downloads`, `money-candidates`) take their own turn, or need none. So
  the class is every in-process row, and the fix stands at the one place all of them pass.
- **No wait on itself**: the rows start at once, and one alone is heavy; no caller of `push-checks` holds a place while it asks.
- **Left as it is**: a push whose record pass is kept still takes a place before it is replayed, as `record check record` does since 511 T93; and the wait's
  notice goes to stderr, where a hand-in's or landing's first pass drops a passing row's words. The notice never enters the row's own lines, so it cannot push out
  the line that names a refusal's file.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the hold | `push/tests.rs`: an in-process row's check finds the place held, by its command form, and free after; a row run as a command asks for none | n/a | none | n/a |
| the wait's end | `places/tests.rs`: 900 with no base, none with one, a named wait kept | n/a | none | n/a |

### T07 Approach (checklist part A)

1. **The goal, in the world.** Hand-ins and landings run side by side, and no process is killed for the memory their record builds hold.
2. **The constraints.** 511 T04's places as they are, their count and waits; a landing never waits without end, since it holds the lane.
3. **Where each comes from.** G: the task line (a place around that row, a landing's wait ended at the 15 minutes (GUESS) of 511 T93). O: its peaks, 427 MB for the check alone and 339 to 392 MB
   for hand-ins, measured 2026-12-23 (`/usr/bin/time`; the memory sampler's log).
4. **Do they describe the world here?** Yes: this machine's own runs over the whole record.
5. **The order.** After 511 T93 (31a5fcf49c), whose list it reads.
6. **The exits.** Green: the row's build holds a place in a hand-in and a landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One hand-in.
9. **Done, measured.** The tests above, and one real `push-checks` run seen to hold a place; the container's memory after the change is not measured.
10. **Before moving a constant.** `PUSH_MOST` is new, a GUESS, in `docs/process/audits/record-places.md`.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Hand-ins at once each hold the peak of item 3 past the places' count, on a container where memguard has killed processes at its cap.

**Found and left?** none

**Performance work?** no - it bounds memory; no time is claimed.

**Decided by a measurement?** no - the task line names the row and the wait; the figures only show its size.

<!-- plan-archive: archived 2026-12-23 -->
### T23 (what to move out of the shared crates, 2026-12-23)

- **Approach**: a measurement, no code. `model.py` reads which crate names which module, and `replay.py` lays the commits to `rust/`
  since 2026-12-20 over each candidate cut; `docs/records/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md` states what they show (2026-12-23).
- **Verdicts**: no crate is split into modules. `shared/queue` pays by six crates no longer naming it, `shared/lane` by its list of
  knobs becoming a settings file, and a small crate takes `coordinator`, `behind` and `guard_files`, measured 2026-12-23 (replay.py). The rest of `shared/base` is left.

### T23 Approach (checklist part A)

1. **The goal, in the world.** An edit of a shared crate recompiles fewer crates.
2. **The constraints.** The task line: the files edited most, who names them, the week's commits replayed; no source changed.
3. **Where each comes from.** G: the GM's words of 2026-12-23; O: the commits, the manifests and the sources.
4. **Do they describe the world here?** Every commit since 2026-12-20 is read, none sampled; lines are today's sizes, tests counted.
5. **The order.** Before the changes it ranks, T26, T27 and T28.
6. **The exits.** Green: the record, its audit entry and a verdict a crate. Red: what failed recorded and the task set down, a claim
   that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Each crate has its edits, who names them, its cuts replayed and its verdict in `results.md`.
10. **Before moving a constant.** n/a, none is moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No fix here.

**Found and left?** none: the changes that pay are the follow-ups this measurement ranks, and the checklist's item 4 names their tasks.

**Performance work?** yes, a measurement of what a commit recompiles. No engine speed is touched.

**Decided by a measurement?** Yes: the changes of T26, T27 and T28 adopted, a split of the shared crates by module declined.
`docs/process/audits/declined-rust-compile-levers.md` ("What to move out of the three shared crates", measured 2026-12-23 (replay.py))
records it and names `docs/records/measurements/2026-12-23/519-t23-shared-crate-cuts/results.md`.

### T23 Filing checklist (in place of the plan review)

1. **Every figure the line names.** In `results.md`: the modules edited most in each crate, who names them, crates and lines recompiled
   before and after each cut, and a verdict a crate; `modules.txt` and `replay.txt` hold the whole output. Compile hours are modeled.
2. **The population and the share sampled.** All 541 commits to `rust/` since 2026-12-20 00:00, merges out, none sampled: 44 touch
   `base`, 63 `lane` and 58 `queue`, measured 2026-12-23 (replay.py).
3. **What it must run before.** The changes it ranks, T26, T27 and T28. It waited for nothing.
4. **What is left and where filed.** Of this measurement, nothing. The changes that pay are each filed: the queue's, filed as T26; the
   knobs' list, filed as T27; the small crate, filed as T28.

