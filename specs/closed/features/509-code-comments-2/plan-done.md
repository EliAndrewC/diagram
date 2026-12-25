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
<!-- plan-archive: archived 2026-12-23 -->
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

<!-- plan-archive: archived 2026-12-23 -->
### T58 (T34's search for files no record names found more than one builder could hold)

- **Approach**: the comments of every file of the row under `rust/guard`, and of each `.rs` file that T34's script still prints when this
  batch is taken up and that no record names by another path, are read and kept, rewritten or removed to 505's standard, comments alone.
  The row holds 36 files and the script printed 15 more, 11 of `rust/gate` and 4 of `rust/guard` (observed 2026-12-23, method: the row
  counted, and the script of `batches/T34.md` run at 22bda146a1).

### T58 Approach (checklist part A)

1. **The goal, in the world.** Someone who opens any Rust file of ours reads why its code is as it is, and nothing of how it came to be.
2. **The constraints.** The standard of 505's spec, S1 to S16, and its marker table; its FR-001, FR-002 (comments alone), FR-003, FR-006 (the
   reader), FR-009 and FR-010; FR-001 and FR-002 here.
3. **Where each comes from.** G: the GM's words of 2026-12-22 that 505's spec quotes. O: each point that spec marks CHOICE, and how a test
   file is read (505's D2, step 4).
4. **Do they describe the world here?** Every batch before this one was worked by them, and no rule had to change.
5. **The order.** 505's D2 within the batch. After T34, whose record names the files left.
6. **The exits.** Green: every file is named as read in the record, and `make builder-checks` reads the change as comments alone. Red: what
   failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each comment is read once and kept, rewritten or removed.
8. **The budget.** One landing.
9. **Done, measured.** `batches/T58.md`: every file named as read, the count before and after with the rule that allows each line left, the
   markers unchanged, the reader's findings answered. T34's script, run again with that record written, prints no file but those that
   505's T54 records by shorter paths. That closes FR-001 and SC-006 of 505 for the files that stood when the batch was taken up; a comment
   written since is not the batch's (505's spec, Edge Cases).
10. **Before moving a constant.** N/A: no code changes.
11. **Before fitting things into room.** N/A.
12. **Before any fix.** N/A: no defect is fixed; the comments are brought to a standard the GM asked for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

