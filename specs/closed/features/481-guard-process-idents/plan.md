# Implementation Plan: guards carry process idents; docs/guards.md goes away

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-07 | **Spec**: `spec.md`

**Input**: `spec.md` (FAITHFUL at round 2, c850deda45); `request.md`, read whole: "The question", "The proposal he approved", "His approval", "His addition" and "His sequencing change" (all 2026-12-07).

## Summary

The feature starts with its first build commit, the split of `docs/guards.md` (spec FR-014, SC-009; FR-012, SC-007). This plan is drafted in sections, by the coordinating session's instruction (2026-12-07): this amendment is its first section, the split alone, built as one task, T01.

**The second section** (D10 to D23, drafted 2026-12-07 after T01 was handed in at 21ef4242a4, built but not yet landed) is the rest of the build, T02, T04 to T10 and T12 to T18: FR-004's count (T02, D11); the split FR-015 asks for (T04, D15; T03 withdrawn, 477 T110 having split `rust/gate/CLAUDE.md` first); FR-009's move (T05, D17); the idents and citations of FR-001 to FR-003, one task a guard-table part, in order (T06 to T10, T12 to T14; D12 to D14); FR-011's and FR-010's moves (T15, T16; D18, D19); the view and FR-013's route (T17, D20, D21); and the close - the parts' removal, FR-007's index, the pointers' and path lists' last move (T18, D22). D23 holds the whole build's file lists for FR-015 and FR-016 (SC-010, SC-011). The "(Summary)" of D4 is answered by D22, and of D8 by D23.

**The third section** (D24, drafted 2026-12-07) is T11, a `[bugfix]` of T01 the coordinating session filed: the parts' relative links, written for `docs/` and one level off in `docs/guards/`, rewritten, and a check that fails on a link resolving to no file.

## Decisions

Each decision the spec leaves to the plan, with its why. A number no measurement backs is labeled GUESS. Where the simpler route was taken, the decision says so.

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T02 to T18 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
## Review history

- 2026-12-07, round 1: FAITHFUL.
- 2026-12-07, round 1 (sections 2 and 3, T02 onward, on 5208a879da): CHANGES REQUIRED, 4 items (D12 retired-row class, no open class; D17 preamble lines 1-10 archived; D19 rows to their decisions; D22 patterns ident directories only), applied.
- 2026-12-07, round 2 (sections 2 and 3, T02 onward, on 39b7255ee2): CHANGES REQUIRED, 1 item (D12 tilde-grep rows not runner?), applied.
- 2026-12-07, round 3 (sections 2 and 3, T02 onward, on c0b4a72884): FAITHFUL.
- 2026-12-07, round 1 (rust/guard's split as built and T02's items, on 8f5c6bd37f): CHANGES REQUIRED, 2 items (T19 unrequested, withdrawn from feature; D12 class (a) grep hits), applied.
- 2026-12-07, round 2 (rust/guard's split as built and T02's items, on c68b6c1365): CHANGES REQUIRED, 1 item (T20 one ident, departure EXCEPTION), applied.
- 2026-12-07, round 3 (rust/guard's split as built and T02's items, on 57238eb1eb): FAITHFUL.

## Task sections

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T05 to T05 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T08 to T08 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T09 to T09 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T10 to T10 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T12 to T12 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T13 to T13 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T14 to T14 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T17 to T17 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T18 to T18 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
