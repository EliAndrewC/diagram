<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T13 Approach (checklist part A)

1. **The goal, in the world.** The GM sees on the status line that the session has taken too many turns today and what woke it, on the day itself.
2. **The constraints.** The status line's refresh stays cheap (`STATUS_SEGMENT_KEPT`); the watchdog's memory stays small, so the read is a child's; the words stand in the
   template (`STATUS_LINE_SAYS_EACH_ONCE.words_in_template`); the count itself wakes nobody.
3. **Where each comes from.** G: the GM's words of 2026-12-24 in `request.md`; O: the counts above.
4. **Do they describe the world here?** Yes: the counts are of the coordinating session's own transcript, by record.
5. **The order.** The count, the status line's fields, the command, then the cap; nothing waits on another task.
6. **The exits.** Green: the tests above, and the table over the live transcript showing the days as counted here. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make session-turns` over the live transcript gives 12-18 to 12-24 as above, with 12-23 and 12-24 marked.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding: 460 turns on 12-23 with nothing that said so until the GM asked.

**Found and left?** none. Fewer wakes are 526 T20's work, already filed; this task counts and says.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T09 to T09 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
<!-- plan-archive: T12 to T12 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T87 Approach (checklist part A)

1. **The goal, in the world.** No Edit of a Makefile leaves a recipe comment that runs a command, wherever its new text begins.
2. **The constraints.** `comment_runs_nothing`, `no_escape`, `safe_forms_pass` and `tree_scanned` of RECIPE_COMMENT_NEVER_RUNS;
   `blocks_kept` of GM_SOURCE_BLOCKS_UNEDITABLE, whose guard shares the reading of an Edit.
3. **Where each comes from.** O: process-drift in 523 T88's close-out; the rules stand as decided.
4. **Do they describe the world here?** Yes: with the old judgment put back the fragment test failed, measured 2026-12-25 (the guard's
   test module run on it).
5. **The order.** After T91, whose detector it hands the file to.
6. **The exits.** Green: the tests of the crates changed and the scan of the tracked Makefiles pass. Red: what failed recorded and the task
   set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks `comment_runs_nothing`: a target named in backticks by such an Edit is let through and runs.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T91 to T88 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
