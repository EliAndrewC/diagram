### T12 Approach (checklist part A)

1. **The goal, in the world.** Each sample says what each held tree's processes hold, and the task report says each task's peak and mean beside its minutes, tokens and turns, with the window's percentiles - the figures a cap is set from.
2. **The constraints.** The task line: PSS from `smaps_rollup` summed over the processes whose cwd is in the tree, keyed by the task holding it; per task peak and mean, a column of `make task-time-turns-and-tokens`, p10/median/p90/p99 over a window; the cap itself only after days of figures.
3. **Where each comes from.** G: RN-226 (the GM, 2026-12-21) through the task line. O: the hand walk of `/proc` above.
4. **Do they describe the world here?** Yes: `smaps_rollup` and `cwd` read for every builder process here, measured 2026-12-21 (a hand walk of `/proc`). The holder form `501 T12` is the usage log's `feature` and `tasks`, measured 2026-12-21 (its last lines read: `"feature":"483","tasks":["T66"]`).
5. **The order.** The logging and the report now; the cap after days of samples (T24).
6. **The exits.** Green: the crate's tests pass with the new readings pinned. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `sampler/tests/pss.rs` pins the sums by holder (a sub-directory counted, `b10` against `b1`, a free tree, a process without a rollup or a `Pss:` line left out); `report/memory/tests.rs` pins peak, mean, the dash, every kept file read and the percentiles; the command test reads both columns and the section from a samples file.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a defect: new measurement. Claim: a sample gives each held tree's PSS, and the report each task's peak and mean.

Decisions:
- The memory columns stand last in the task table, after `build min`, so every existing column keeps its place; the task line's "beside minutes, tokens and turns" read as the same row.
- A light tree's memory is read too, though `held` leaves it out of the builder count: the cap is per builder, a light one included.
- Lines without `"tree_pss"` are skipped by a substring test before parsing: a week's files are about 135 MB, measured 2026-12-16 (477 T630's figure in `sampler.rs`'s note), almost all of it before this field.

**Found and left?**
- The cap itself and its named warning before memguard's kill need days of `tree_pss` samples, which no tree has yet. Not fixed here: no figures exist until this lands and runs. Filed as T24; lands before T16.
- `measure_lane`'s `crate_split` test `each_pass_s_cargo_takes_a_build_slot_and_the_pool_s_tokens` red twice in this tree's dependents' run (tokens=2 where it wants 1) while 8 builders built: it counts the live pool's tokens, and this task touches neither `crate_split` nor `build-slot.sh`. Not fixed here: another crate's test of the live slot pool, outside this task's change. Filed as T28; lands before T16.

**Performance work?** yes - a measurement task: it measures where memory goes per builder (451 FR-013).

**Decided by a measurement?** no - the cap's decision is T24's, on the figures this task starts.
<!-- plan-archive: T13 to T13 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T40 Filing checklist (in place of the plan review)

1. **Every figure the line names.** Promotion's check minutes before and after: the record's "Promotion's runs, whole". The builders' `builder-checks` build seconds on the same crates: its first table. The verdict: adopted, retuned to 15.
2. **The population and the share sampled.** Every correctness-tier run and every green build line of both kinds from 2026-12-20 15:00Z to 2026-12-24 06:20Z, none sampled; the 8 v 8 comparison holds 638 promotion builds and 141 builders' builds of crates seen on both sides. Before T37 there were 4.4 hours at 8 builders, not a day.
3. **What it must run before.** 522 T48, which it files; it waited for T37's landing. The builder count's 2026-12-21 interim of 6 named it, and the count has since moved on its own.
4. **What is left and where filed.** The retune and its comparison, filed as 522 T48.
<!-- plan-archive: T49 to T49 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
