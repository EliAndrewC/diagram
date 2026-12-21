# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/07-t18-to-t21.md`
- `plan/08-t23-to-t26.md`
- `plan/09-t27-to-t34.md`
- `plan/10-t35.md`
- `plan/11-t36-to-t33.md`
- `plan/14-t39-to-t45.md`
- `plan/15-t46-to-t48.md`
- `plan/16-t52-to-t53.md`
- `plan/17-t54-to-t50.md`
- `plan/18-t55-to-t58.md`
- `plan/19-t60-to-t09.md`
- `plan/20-t56-to-t64.md`
- `plan/22-t68-to-t71.md`
- `plan/23-t72-to-t73.md`
- `plan/24-t75-to-t78.md`
- `plan/25-t79-to-t80.md`
- `plan/28-t87-to-t88.md`
- `plan/30-t92-to-t94.md`
- `plan/31-t97-to-t99.md`
- `plan/32-t26.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T92 to T92 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

### T92 repair r687 (develop 9dfc7d1157 red in land_carry: reviewer-notes part-18.md ends in a blank line, its merge with itself not itself)

- **Approach**: `carry::tests::notes::every_current_notes_part_merged_with_itself_is_itself` (T92's split put it at
  `land_carry/src/carry/tests/notes.rs`) failed on develop and on snapshot check-3483 alike, its two texts the same but for the
  end (observed 2026-12-21, method: the gate's output `l7r-lane/attempts/check-3483.log` and `check-3483-develop.log`).
  `docs/process/reviewer-notes/part-18.md` ends `\n\n` since RN-228's commit 102ac8f8b6; it is the only part that does (observed
  2026-12-21, method: `tail -c 2` of each part). The merge by item ends a part at one line end (`carry/notes.rs`'s header,
  477 T443), the right form for a merged file, so the fix is the document's: its trailing blank line taken out. The rule is
  left as it stands: a trailing blank line is no content, and the test is what caught it.
- **Red first**: not run on the old code again: the fault was seen happen in both gate logs above, and the test that shows it
  stands unchanged.

### T92 Approach (repair r687, checklist part A)

1. **The goal, in the world.** develop's land_carry tests pass again, and the next snapshot holds the fix.
2. **The constraints.** One commit on staging's tip; the RN-228 item's words unchanged; history not rewritten.
3. **Where each comes from.** O: the two gate logs and the part's last bytes, read 2026-12-21. G: 477 T443's rule that a part
   merged with itself is itself (`carry/notes.rs`).
4. **Do they describe the world here?** Yes: `git diff` is the one deleted blank line and this section.
5. **The order.** Any time before the next snapshot.
6. **The exits.** Green: `make builder-checks CRATE="rust/gate/crates/land_carry"` clean. Red: what failed recorded and the
   task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: every part was checked for the same ending.
8. **The budget.** One hand-in.
9. **Done, measured.** land_carry's tests all pass (method: `make builder-checks CRATE="rust/gate/crates/land_carry"`).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.

### T92 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The red: 1 test of land_carry's 299 failed on develop 9dfc7d1157 and on check-3483; with
   the part's last blank line taken out, `carry::tests::notes`'s 5 tests pass (observed 2026-12-21, method: the gate logs and `make rust-test ONLY="carry::tests::notes"`).
2. **The population and the share sampled.** All 18 parts of `docs/process/reviewer-notes/` were read for their ending (observed 2026-12-21, method: `tail -c 2` of each); part-18
   alone ended in a blank line.
3. **What it must run before.** The next correctness-tier snapshot, which holds it; nothing else waits on it.
4. **What is left and where filed.** Nothing left.
