# 528-undocumented-process-decisions - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-25 -->
### T02 (the survey's findings 11.29 and 12.74: the account the lane's runner starts a builder on has no process decision)

- **Approach**: a new ident, `docs/process/BUILDER_ACCOUNT_BY_KNOB/`, by `findings/how.md`. Both findings are one subject read twice, and the code (`rust/gate/crates/lane_dispatch/src/dispatch/account.rs`, `account/spend.rs`, `run/soft_cap.rs`, `offer.rs`) holds
  these rules in it: `account_by_knob`, `key_replaces_login`, `keys_in_one_file`, `spent_key_passed_over`, `refused_not_login`,
  `spend_from_transcripts`, `soft_cap_not_for_keys`. Documents and comments alone change.
- **Placement** (`docs/process/placement-checklist.md`): no standing ident answers yes to either question. `POOL_TREES_KEPT_BUSY` says when a
  free tree is filled, `MEASURED_MAX_BUILDERS` how many run, `BUILDER_SCHEDULING_POLICY` in what order; none is weighed again when the
  account changes. The runner's pause at the soft cap is the finding `soft_cap_starts_nothing` of the group `POOL_TREES_KEPT_BUSY` and is
  left to it; that a key's builders stand outside the pause follows from the account and is taken here.
- **Sources**: 499 T26 and its request (the GM, 2026-12-20), 499 T40, 511 T23's plan item on the keys, 519 T20, `docs/process/audits/builder-account.md`.
  A reason none of them gives is written as unexplained.
- **The numbers**: the $30 margin and the 600 s a launch's transcript is looked for in carry a choice, so either is a value of the ident, a GUESS
  as its source says. The price table chooses nothing about the work, so its `NONE` stays.
- **Citations**: each `GUESS` mark of `account.rs` and `account/spend.rs` is answered, each rule is cited where it is carried, the audit entry cites those it states, and each test of a rule
  names it (`Asserts`). The tests of other subjects in the citing files are listed in `untested_by_design`.
- **Limits written in `why.md`, not faults**: a launch with no matching transcript counts nothing; `L7R_SPENT_BEFORE_<ACCOUNT>` carries no month,
  so it counts until it is edited. No source decided otherwise for either.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T02 Approach (checklist part A)

1. **The goal, in the world.** Someone changing which account builders run on finds what was chosen, and why, from the code's own citation.
2. **The constraints.** 528 FR-002 to FR-006: documents and comments alone, a reason only from a named source, each finding given its outcome.
3. **Where each comes from.** G: the GM 2026-12-24 (528 request.md) and 2026-12-20 (499 request.md, T26). O: the code as it stands at develop `ae7a15203a`.
4. **Do they describe the world here?** Each rule was read in the code that carries it, not taken from the finding's words.
5. **The order.** Independent: no task waits on it; the group `POOL_TREES_KEPT_BUSY` keeps the runner's pause.
6. **The exits.** Green: `make builder-checks` with `check process-idents` in it. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `check process-idents` passes over the ident, and both lines of the group's file hold an outcome naming a rule of its card.
10. **Before moving a constant.** n/a, none is moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a, no behavior changes.

<!-- plan-archive: archived 2026-12-25 -->
### T03 (the survey's group BUILDER_MEMORY_WARNED: a builder's memory warning, built by 501 T12 and T24, that no card states)

- **Approach**: a new ident, `docs/process/BUILDER_MEMORY_WARNED/`, made of the findings of the group's file as the code stands. Its rules:
  `warned_at_next_call`, `once_a_crossing`, `own_builder_alone`, `cap_is_a_setting` (the knob `builder-mem-gib`) and `tree_sum_judged` (what is
  summed, and what the sum misses). Each is cited in comments where it is carried: `sampler/over.rs`, `sampler/pss.rs`,
  `builder_memory_hooks.rs`, `tree_memory.rs` (in place of its `GUESS`) and `docs/process/audits/builder-memory-cap.md`; each test of
  them names its rule. `over.rs`'s `GIB` keeps its `NONE`: the bytes of a unit choose nothing.
- **Why an ident of its own**: `MEASURED_MAX_BUILDERS` says how many builders run, from what the machine carries, and
  `MEMORY_BOUGHT_WITH_TIME` makes chosen work slower to hold less. Neither rule is this one, and moving either weighs nothing here again.
- **Reasons**: taken from the GM's words of 2026-12-21 (499 request.md, RN-226), 501's T12 and T24 sections, the T24 results and the
  audit register. Where none gives one (why Bash alone, why once a crossing), `why.md` says so.
- **Measured**: the first self-assessment run: no crossing and no warning in the first two hours, over 740 tasks since 2026-12-22 a peak
  of 3.14 GiB at p99, 8 tasks past 3 GiB, measured 2026-12-25 (`sampler.log`, `make guard-log GUARD=builder-memory`, T24's `read.py`).
- No tool's behavior changes: comments and documents alone.

**Found and left?**
- The sampler keeps the trees it has warned in memory alone and re-runs itself when rebuilt, so one crossing can be told twice, against
  `once_a_crossing` (read in `over.rs` and `sampler.rs`'s `rerun`, 2026-12-25). `why.md` says so. Not fixed here: this feature changes no
  tool's behavior (FR-006). Filed as T92; lands before T91.

### T03 Approach (checklist part A)

1. **The goal, in the world.** Someone about to change the memory warning reads what was chosen and why, in one place the code names.
2. **The constraints.** The spec's FR-002 to FR-006, `findings/how.md`, `docs/process/process-format.md`.
3. **Where each comes from.** G: the GM's request of 2026-12-24 (`request.md`); O: the format's rules, checked by `check process-idents`.
4. **Do they describe the world here?** Yes: each rule was read in the code that carries it, and each reason in its source.
5. **The order.** The files, then the citations, then the outcomes in the group's file.
6. **The exits.** Green: `make builder-checks` and a CLEAR review. Red: what failed recorded and
   the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One hand-in.
9. **Done, measured.** `check process-idents` passes, and no finding of the group is without an outcome.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a
12. **Before any fix.** n/a: nothing is fixed.

**Performance work?** no

