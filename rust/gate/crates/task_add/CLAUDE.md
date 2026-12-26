# `task_add`: a task filed, moved, tagged or withdrawn

A file's head comment says how it works and why. Under `src/`: `task_add.rs` is `make task-add`, `task_tag.rs` is `make task-tag`,
`task_withdraw.rs` is `make task-withdraw`. `closing_report.rs` writes a feature's report when its last task closes, at a hand-in, a tick
or a move, and closes the feature a move emptied.

A filing archives nothing and cuts no file into parts: the filing onto `staging` does, in the `land_filing` crate. As it is filed a task
joins the run list or is held from it.

In `src/task_add/`:

- What a task gets: `id.rs` (the next free id, over every tree and branch), `kind.rs`, `procedure.rs` (also what a conversion touches),
  `rank.rs`, `priority.rs` (its place on the priority's list), `waits.rs`, `checklist.rs` (what a measurement or a documents task answers).
- What refuses a filing: `cap.rs` and `closed.rs` (a full or closed feature), `trivial.rs`, `carried.rs` (a batch's finding already filed),
  `held.rs` (a tree whose hand-in would not carry the task).
- After it is written: `checked.rs` and `quick.rs` run `make quick`'s checks over it and take it out again on a new red.
- Where it goes from there: `coordinator.rs` (onto `staging` at once), `released.rs` (from a tree already released), `in_flight.rs` (the lock
  it shares with a hand-in of the same tree), `wrote.rs` (what was written, for a caller that commits it).
- A small finding noted under an open task in place of a task: `fold.rs` suggests it, `fold/into.rs` is `FOLD_INTO=`.
- `own_file.rs`: the file of its own that every filing makes.
- Why a filed task is, or is not, on the run list: `hold_filed_as` (`rust/guard/shared/lane/src/pool_hold.rs`), which `task_add.rs` calls.
  `parents.rs`: whose follow-up it is. `close_out.rs`: a close-out's fix round, held from the run list.
- `task_move.rs` and `task_move/`: `make task-move`, a closing feature's open tasks carried into its successors. `gather.rs` reads them,
  `fill.rs` shares them out, `rewrite.rs` renumbers their text, `records.rs` copies the rulings and repairs that name them.
  `TO=standalone` makes them standalone tasks. `one.rs` is `T=`, one task moved alone, and the waits that name it renamed. `lookups.rs` calls it for a closing
  feature's open lookups. `layout.rs` is `make specs-move`, the one move of `specs/` to `open/` and `closed/`:
  `layout/refs.rs` makes references by path numbers, `layout/types.rs` the types given it by hand (the signs: `l7r_records::features::work_type`).
