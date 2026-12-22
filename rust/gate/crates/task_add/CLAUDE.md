# `task_add`: a task filed, moved, tagged or withdrawn

A file's head comment says how it works and why. Under `src/`: `task_add.rs` is `make task-add`, `task_tag.rs` is `make task-tag`,
`task_withdraw.rs` is `make task-withdraw`.

A filing writes its box and its plan section and nothing else. `tasks.md` and `plan.md` are archived and cut into parts by the filing onto
`staging`, in the `land_filing` crate.

In `src/task_add/`:

- What the box gets: `id.rs` (the next free id, over every tree and branch), `kind.rs`, `procedure.rs` (also a conversion's queue entry),
  `rank.rs`, `waits.rs`, `checklist.rs` (what a measurement or a documents task answers).
- What refuses a filing: `cap.rs` and `closed.rs` (a full or closed feature), `trivial.rs`, `carried.rs` (a batch's finding already filed),
  `held.rs` (a tree whose hand-in would not carry the box).
- After it is written: `checked.rs` and `quick.rs` run `make quick`'s checks over it and take it out again on a new red.
- Where it goes from there: `coordinator.rs` (onto `staging` at once), `released.rs` (from a tree already released), `in_flight.rs` (while the
  same tree hands in), `wrote.rs` (what was written, for a caller that commits it).
- A small finding noted under an open task in place of a box: `fold.rs` suggests it, `fold/into.rs` is `FOLD_INTO=`.
- `own_file.rs`: `FORM=file`, a task as a file of its own.
- `parents.rs`: whose follow-up it is, for a run list. `close_out.rs`: a close-out's fix round, held from the run list.
- `task_move.rs` and `task_move/`: `make task-move`, a closing feature's open tasks carried into its successors. `gather.rs` reads them,
  `fill.rs` shares them out, `rewrite.rs` renumbers their text, `records.rs` copies the rulings and repairs that name them.
