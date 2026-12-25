Changes that promotion throws out together are often red for causes that lie close to each other, and a builder for each reads the same
code twice and may mend one against the other.

- **`later_joins`: a repair is not what promotion is waiting on**, so doing two in turn costs little.
  Joining covers promotion alone. A batch bound for main has its reds mended by the batch's one fix-up instead.
- **`task_by_task`: a commit for each task keeps each one's purpose apart**, and lets one land though the other is not ready.
- **`open_whether_running`: a builder not yet briefed is briefed on the repair as it then stands**, and one that ended leaves it open
  for the next. A builder at work takes no second message, so it is stopped and started again in its tree, its edits kept, on a brief that
  names every task the repair now holds. One whose hand-in is running is left to finish, and the repair stays open for the added task.
- **`others_apart`: those two need something other than a mend to the change.**
  - One that could not be taken out cleanly gets a repair of its own, which fixes it on top of `staging`
    (`RED_CHANGE_TAKEN_OFF_STAGING.stopped_revert_repaired`).
  - One held for the arbiter is taken out with no repair, and gets one of its own once the ruling is recorded
    (`ROUND_ARBITER_RULES_AT_TRIPWIRE`).
- **`briefed_as_its_repair`: work handed in under a plain brief does not answer the ejection**, so the task's tick is still refused.
  - It covers every open repair the lane files, not promotion's alone, since each holds its tasks' ticks. A fix-up is left out: the
    tasks it names are its whole batch's, not ones thrown out.
  - A plain brief made before the repair was filed is `REPAIR_TREE_AT_ITS_REF`'s.
