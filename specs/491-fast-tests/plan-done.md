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

