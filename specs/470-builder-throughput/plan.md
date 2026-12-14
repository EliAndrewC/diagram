# Implementation Plan: builder throughput - feature 462's open tasks of that category

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: `spec.md`

**Input**: `request.md`; feature 462's `plan.md`, whose task sections these are.

## Summary

A container (`request.md`): the tasks of this category open in feature 462 on 2026-12-01, moved here by 462 T645. It has no design of its own: each task's plan is the section it carried from 462, moved whole, its headings renumbered to this feature's id and nothing else changed. A bare `T<n>` in a section means 462's task of that number (and, in a section 462 took from 451, 451's; a D-number, FR or SC such a section names is 451's or 462's, as it was there). A section's review verdict, where 462's or 451's `plan-review.json` holds one, stays in that record.

## Task sections

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-01 (feature 375 FR-044) -->
<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T13 to T13 moved to plan-done.md, 2026-12-02 (feature 375 FR-044) -->
<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T20 to T20 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T21 to T21 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->
<!-- plan-archive: T59 to T59 moved to plan-done.md, 2026-12-03 (feature 375 FR-044) -->

<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-12-04 (feature 375 FR-044) -->
<!-- plan-archive: T93 to T93 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T96 to T96 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T117 to T117 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T118 to T118 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->

<!-- plan-archive: T123 to T123 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T124 to T124 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T125 to T125 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T126 to T126 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->

<!-- plan-archive: T127 to T127 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T128 to T128 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->

<!-- plan-archive: T131 to T131 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T132 to T132 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T133 to T133 moved to plan-done.md, 2026-12-05 (feature 375 FR-044) -->
<!-- plan-archive: T134 to T134 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T137 to T137 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T136 to T136 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T139 to T139 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T145 to T145 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T161 to T161 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

<!-- plan-archive: T168 to T168 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->
<!-- plan-archive: T169 to T169 moved to plan-done.md, 2026-12-06 (feature 375 FR-044) -->

### T110 repair r516 (check-2620 red in hooks-changed: test-set-down-hooks.sh 15 of 46 under a headless entrypoint)

- **Approach**: check-2620 (f812d9e396, 477 T462 repair r509's revert of the archive-merge fold) went red in hooks-changed on
  `test-set-down-hooks.sh`, 31 passed and 15 failed - every case asserting the idle check's refusal (exit 2) got 0 and an
  empty stderr. The revert is not the cause: the red traces to T110 (0072e8f32e), whose idle check passes a Stop at once where
  `CLAUDE_CODE_ENTRYPOINT=sdk-cli` (a headless `claude -p`), and `tests/hooks/hookrun.sh` clears the session's `*_OK` escapes
  and the lane runner's `L7R_LANE_AGENT` (T99) but not that variable, so a suite run from a headless session or the lane's
  runner reads every fixture Stop as headless. Measured 2026-12-14 in b1: red-first `make hooks-test SUITE=set-down-hooks`
  with the old `hookrun.sh` 31 passed, 15 failed (the gate's own count); the suite run bare with only `L7R_LANE_AGENT` unset
  the same 15 red, with both unset 46 passed. The fix: `hookrun.sh` unsets `CLAUDE_CODE_ENTRYPOINT` beside `L7R_LANE_AGENT`,
  a case that tests the entrypoint setting its own (as test-feature-approval-hooks.sh and test-budget-change-hooks.sh already
  do); after it the same command is green, 46 of 46. The reverted archive code (f812d9e396) is handed in unchanged beside it.
  An earlier red of the same suite (`l7r-hooks-failed/20261213T2217*-set-down-hooks.sh`) fits the same cause.

### T110 Approach (checklist part A)

1. **The goal, in the world.** A hook suite gives the same verdict whoever runs it - a GM's interactive session, a headless
   builder or the lane's runner.
2. **The constraints.** T110 (a headless Stop passes at once) and T99 (the runner's marker cleared from suites) both stand.
3. **Where each comes from.** O: the gate's log check-2620.log and the red-first runs above; T99's comment in `hookrun.sh`.
4. **Do they describe the world here?** Measured: `env` in this headless builder holds `CLAUDE_CODE_ENTRYPOINT=sdk-cli`.
5. **The order.** After T110 and T99; before check-2620's snapshot is taken again.
6. **The exits.** Green: `make hooks-test SUITE=set-down-hooks` all green in a headless session. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the suites that read the variable (test-feature-approval-hooks.sh, test-budget-change-hooks.sh; observed 2026-12-14, method: grep of tests/hooks/) set it per case.
8. **The budget.** One landing.
9. **Done, measured.** The suite green under `CLAUDE_CODE_ENTRYPOINT=sdk-cli`, 2026-12-14.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a - nothing is fitted in this task.
12. **Before any fix.** A defect: a hook suite red for every snapshot whose correctness tier runs it from a headless session, ejecting work that breaks nothing (check-2620).

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.
