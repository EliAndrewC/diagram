# Implementation Plan: the landing, lane and tier pipeline - feature 462's open tasks of that category

**Branch**: none (main, in a session clone) | **Date**: 2026-12-01 | **Spec**: `spec.md`

**Input**: `request.md`; feature 462's `plan.md`, whose task sections these are.

## Summary

A container (`request.md`): the tasks of this category open in feature 462 on 2026-12-01, moved here by 462 T645. It has no design of its own: each task's plan is the section it carried from 462, moved whole, its headings renumbered to this feature's id and nothing else changed. A bare `T<n>` in a section means 462's task of that number (and, in a section 462 took from 451, 451's; a D-number, FR or SC such a section names is 451's or 462's, as it was there). A section's review verdict, where 462's or 451's `plan-review.json` holds one, stays in that record.

## Task sections

<!-- plan-archive: T02 to T282 moved to plan-done.md, 2026-12-09 (feature 375 FR-044) -->
### T284 (468 T282's found-and-left: a preflight md-size red on a file several changes of the batch hold routed to each of them)

- **Approach**: `rust/gate/crates/lane/src/attribute.rs`'s `refusal` reads an md-size row (`Kind::MdSize`, 468 T282) whose file
  two or more changes of the batch hold (`shared`) as a row naming no change - `Refusal::Unnamed`, the session's stop, as a file
  no change holds already is - in place of 461 T109's several-change row rule, which routed it `refusal` to each. It then takes
  the existing road: `attempt::read_refusal` -> `spec_taken::took` (staging's roll-over since the snapshot re-runs it) ->
  `unowned::read`, which ends a snapshot batch naming the file and its owner (otherwise stops the runner), nothing ejected.
  `unowned.rs`'s `shared` adds ` - <file> is held by <n> of the batch's changes, its growth theirs together: no one builder's to
  answer (468 T284)` to that line, so its `a row naming no change of the batch` (a wording `land`'s `file_staged/held.rs` reads,
  so kept) is not read as no change holding the file; `by_files` is `beside`'s per-change file read, factored out for both.
  A row on a file ONE change holds is still named to it (T282). Measured 2026-12-10, method: the red-first run below.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a shared md-size file is the session's stop | `attribute/tests/md_size.rs`'s `a_file_several_changes_hold_is_the_session_s_stop`, `runner/run/tests/snapshot/unowned.rs`'s `an_md_size_row_on_a_file_two_changes_hold_ends_the_batch_naming_them` (red on the old code, 2 of 2, measured 2026-12-10 (`make rust-test ONLY="attribute::tests::md_size runner::run::tests::snapshot::unowned"`)) | n/a (lane tooling, no engine output) | none | n/a |

### T284 Approach (checklist part A)

1. **The goal, in the world.** A batch whose preflight stops on md-size for a file several of its changes grew (a feature's
   plan.md) ends as the session's stop naming the file, its owner and how many changes hold it - no builder is handed a growth
   it cannot answer alone.
2. **The constraints.** 468 T282's reading of md-size rows; 461 T109's routing of rows (a row naming several changes routes each,
   kept for every other row); 468 T11's ending of a snapshot batch on files; the task line's question.
3. **Where each comes from.** O: 468 T282's report (its found-and-left); R: the md-size line's own route ("append no more here
   until the roll-over task ... or build that roll-over now", `l7r-lane/attempts/lane-370-2.log`).
4. **Do they describe the world here?** Yes: the fixture's line is that log's verbatim (T282's `PLAN_LINE`), measured 2026-12-10 (`grep md-size` over `l7r-lane/attempts/lane-370-2.log`).
5. **The order.** After 468 T282 (on staging); lands through the lane.
6. **The exits.** Green: both new tests and the lane crate's tests pass, measured 2026-12-10 (`make builder-checks CRATE=rust/gate/crates/lane`). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/lane ONLY="attribute::tests::md_size
   runner::run::tests::snapshot::unowned"`: 2 failed, 10 passed on the old code (`Named` with both changes; the snapshot batch
   ejected both, 2 ejected), all passed on the new.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The session sees one stop line naming the shared file and how many changes hold it, where it saw each of
    those changes ejected `refusal` with the same line and a fresh builder each to hand the same growth in again.

**Decisions:**
- The session's stop, not a route to the changes: the simpler sound route - one condition beside the no-change rule, reusing
  `unowned`'s whole road. Splitting the growth among the changes (or naming the last writer) would be a new rule no measure
  supports, and the md-size line's own fix is the file's roll-over or split, a session's filing, never a change's code.
- Only md-size rows: other rows naming several changes keep 461 T109's routing (each can be a change's own defect); the task
  names md-size alone.
- The stop line's wording kept and a clause added: `a row naming no change of the batch` is read by `land`'s
  `file_staged/held.rs`, so changing it would move a reader; the clause states how many changes hold the file.
- No new setting (the count `> 1` is the rule itself, no knob), so no PROCESS: citation is owed.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

