# Implementation Plan: the comments in the Rust code, second part

**Date**: 2026-12-23 | **Spec**: `spec.md`

## Summary

34 batches, one builder each (observed 2026-12-23, method: the rows of `batch-files.tsv`), worked by the plan of 505: its decisions, D1 to D8, bind here and are not repeated
(`make plan-section F=505 HEADING=D2`, and so for each). The spec named there is 505's.

## Rules Check

- **The historical grounding bookends**: N/A, no map changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, no map changes.

## The tasks

### T01, T02, T03, T04, T05, T06, T07, T08, T09, T10, T11, T12, T13, T14, T15, T16, T17, T18, T19, T20, T21, T22, T23, T24, T25, T26, T27, T28, T29, T30, T31, T32, T33, T34 Approach (checklist part A)

One block for the batches of this feature: they differ only in their files, a row each in `batch-files.tsv`.

1. **The goal, in the world.** Someone who opens a file of the batch reads why its code is as it is, and nothing of how it came to be.
2. **The constraints.** The standard of 505's spec, S1 to S16, and its marker table; its FR-002 (comments alone), FR-003, FR-006 (the
   reader), FR-009 and FR-010; FR-001 and FR-002 here.
3. **Where each comes from.** G: the GM's words of 2026-12-22 that 505's spec quotes, his go-ahead of that afternoon among them. O: each
   point that spec marks CHOICE, the size of a batch (505's D6), and how a test file is read (505's D2, step 4).
4. **Do they describe the world here?** The first wave says so: its readers' findings were mended or answered and no rule had to change.
5. **The order.** 505's D2 within a batch, its D8 between them. T34 alone waits: for T01 to T33 by its box line, for each open batch of 505 by a queue entry
   (FR-002). The scheduler does not hand out two of one crate at once.
6. **The exits.** (e) conform as the rules stand. A batch too large for its builder: 505's D2, step 7, and for
   T34, whose left files no later batch would take, further batches filed before it is ticked, the last of them held to T34's measure (FR-002). Red: what failed recorded and the task
   set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each comment is read once and kept, rewritten or removed.
8. **The budget.** One landing a batch.
9. **Done, measured.** Its record in `batches/`: every file of its row named as read or as left, the count before and after with the rule that
   allows each line left, the markers unchanged, the reader's findings answered; and `make builder-checks`, which reads the change as comments alone.
   T34 also: every `.rs` file of 505's FR-001 is named as read in a record of the two features, or stands in the row of a further batch, by
   a command that compares them with `git ls-files`; the last batch has no such row to count.
10. **Before moving a constant.** N/A: no code changes.
11. **Before fitting things into room.** N/A.

What a batch notices goes into its record (505's D7), never into this block.

