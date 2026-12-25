### {T} (what a link does not serve, for `map-data/`)

- **Serves**: FR-027, FR-011.
- **What changes**, each taking `map-data/` beside `l7r/diagram/`, which changes nothing while no such folder stands. Found on 2026-12-25; the task
  completes the list by `git grep`:
  - what asks git for the files under the old path (`ls-files`, `ls-tree`, `<commit>:<path>`), which sees one link there: `owed/record/modals.rs`
    and `delta.rs`, `claims/report.rs`, `cohort/push.rs`, `tree/delta.rs`, `tree/stamp.rs`, `research/tools/memo.rs`;
  - what compares a path's text: `owed/record/owed.rs`, `cohort/push.rs`, `measure/work_budget_review.rs`, `plan/checklist.rs`, `task_tick/wording.rs`,
    `tree/checks.rs`, `pool/cache/engine.rs`, `land_carry/carry/keyed.rs`, the guard's `records/features/numbered.rs` and `queue/builder_queue/policy/held.rs`,
    and the `reads` of the `pool`, `research` and `mode_a` manifests, by which a change of a data file picks the tests to run;
  - what adds to git a file it wrote there by the old path;
  - `.gitattributes`: the `merge=keyed` line of `glossary.json`, given again for the new path.
- **Done**: tests, in a scratch tree with `map-data/` and the link: a changed pop-up, glossary term and `types.json` owe what they owe today; a
  comparison of a commit before the move with one after it finds each file.

### {T}, T57 Approach (checklist part A)

1. **The goal, in the world.** The folder can move and no check stops looking at it unseen.
2. **The constraints.** FR-027: no reader is changed to the new path here, only taught both.
3. **Where each comes from.** G: his words of 10:15, and of 2026-12-25, 5:41 PM. O: the sites listed above, by `git grep`.
4. **Do they describe the world here?** Listed 2026-12-25; a site that opens the file by path is served by the link and is not in the list.
5. **The order.** This task, T57, then the readers and the link's end.
6. **The exits.** Green: `make builder-checks` and `make static` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** A site whose failure is silence, a listing that comes back empty: each has a test on the moved tree.
8. **The budget.** One landing a task.
9. **Done, measured.** The tests above.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.
