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
