# 528-undocumented-process-decisions - the plan's finished sections (feature 375 FR-044; no review reads this file)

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

