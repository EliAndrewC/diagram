<!-- plan-archive: T09 to T09 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T15 Approach (checklist part A)

1. **The goal, in the world.** Finished page work whose conflicts its session has settled reaches `staging` at the session's end.
2. **The constraints.** `staging`'s first-parent line stays its own; no change of either side is lost; nothing of `develop`'s or `main`'s
   comes by this door.
3. **Where each comes from.** O: the head comments of `file_staged.rs` and `replay.rs`, and the ten logs.
4. **Do they describe the world here?** Yes: the ten filings above, 2026-12-24.
5. **The order.** After nothing; T17 and T18 are apart from it.
6. **The exits.** Green: the tests above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through
   `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests, and the merged pages3 commits clean as measured above.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Finished pages stay off the record and out of the maps until someone files them by hand, as pages3's were.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T16 to T17 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T37 Approach (repair r716, checklist part A)

1. **The goal, in the world.** T37's work reaches `develop`, and rewording the line in its own crate no longer breaks a test elsewhere.
2. **The constraints.** `GUARD_MESSAGE_TERSE.worst_case_held`; `LIVE_RUN_NOT_ABANDONED.wait_named`, as T37 left it.
3. **Where each comes from.** O: `attempts/check-3957.log`, which prints the failing assertion and the message.
4. **Do they describe the world here?** Yes: the log's message is the one `run_said` gives in this tree.
5. **The order.** T37's commit, then this on top, handed in together.
6. **The exits.** Green: `make builder-checks` of `rust/guard` and `rust/guard/run_state`. Red: what failed recorded and the task set down, a claim that it
   cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both crates' tests are green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A copied wording ejected a sound change and cost a repair.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
