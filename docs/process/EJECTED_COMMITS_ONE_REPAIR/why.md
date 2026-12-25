Changes that promotion throws out together are often red for causes that lie close to each other, and a builder for each reads the same
code twice and may mend one against the other.

- **`later_joins`: a repair is not what promotion is waiting on**, so doing two in turn costs little.
- **`task_by_task`: a commit for each task keeps each one's purpose apart**, and lets one land though the other is not ready.
- **`open_whether_running`: a builder not yet briefed is briefed on the repair as it then stands**, and one that ended leaves it open
  for the next.
- **`others_apart`: those two need something other than a mend to the change.** It covers promotion alone. A batch bound for main has
  its reds mended by the batch's one fix-up instead.
- **`briefed_as_its_repair`: work handed in under a plain brief does not answer the ejection**, so the task's tick is still refused.
  - The missing `REPAIR=` is not filled in, because the brief may name more tasks than the repair has, and would be refused for that.
  - It covers every open repair the lane files, not promotion's alone, since each holds its tasks' ticks. A fix-up is left out: the
    tasks it names are its whole batch's, not ones thrown out.
  - A plain brief made before the repair was filed is `REPAIR_TREE_AT_ITS_REF`'s.
