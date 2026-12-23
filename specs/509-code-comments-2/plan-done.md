# 509-code-comments-2 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-23 -->
### T48 (the task line: `make archive-split`'s help states a bound and a rule the code no longer has)

- **Approach**: the `##` line of `archive-split` in the Makefile restated from the code, and `docs/generated/make-targets.html`
  regenerated from it by `make docs`. Read 2026-12-23 in `rust/guard/shared/records/src/features/archive.rs`,
  `rust/gate/crates/plan/src/plan/split.rs` and `rust/gate/crates/task_tick/src/tick.rs`:
  - a Markdown part holds at most `MD_BOUND`, 20,000 bytes, and 64 KiB (`BOUND`) is the bound of the plan review's JSON parts
    alone, which the help did not name (observed 2026-12-23, method: the constants read in archive.rs);
  - a run of tasks larger than the bound is cut at line breaks (`cut`), so "whole task by whole task" has that exception;
  - the tick's `fold` runs where `archive/` stands or where a flat record is past `TRIGGER` (`MD_BOUND`), so the command is not the
    one way a feature is first split.
- **Cause**: the help line disagrees with the code's bound and trigger, and nothing compares the two.
- **Every other site**: `git grep` for `64 KiB`, `65,536`, `first split` and `archive-split` over the Makefile, `scripts/`, `rust/`,
  `docs/` and `.claude/`: the generated page alone repeats the help. `docs/process/reviewer-notes/part-9.md:48` also says 64 KiB,
  in a note dated 2026-11-29 of what stood then, and stays; `PLAN_READ_BY_SECTION`'s knob row names `BOUND`, still 64 KiB.

### T48 Approach (checklist part A)

1. **The goal, in the world.** A session that reads `make help` or the generated page learns what `make archive-split` writes, how large each part is, and that the tick splits a record past the bar unasked.
2. **The constraints.** The Makefile's `##` line is the one source of the generated page; no recipe, constant or behavior changes.
3. **Where each comes from.** O: the constants and `fold`'s condition read in archive.rs, the JSON cut in split.rs, the tick's call in tick.rs.
4. **Do they describe the world here?** Yes: each statement of the new line was read in the code named above on 2026-12-23.
5. **The order.** Nothing waits for it, and it waits for nothing.
6. **The exits.** Green: `make docs` leaves the generated page in step with the line, and the first tier's checks pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** A `git grep` for `of at most 64 KiB` finds the new line and page naming the plan-review.json entries alone, beside dated records.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a
12. **Before any fix.** The help states a bound the code does not hold and calls the command the one way a feature is first split, so its reader expects larger parts and runs a command the tick makes needless.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
