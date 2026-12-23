Changes put out of promotion while a repair of an earlier one is open join that repair, under one builder

- `later_joins`: when promotion from staging to develop finds a change red and takes it out, and a repair of an earlier such change is
  still open, the new one is added to that repair. No second repair or builder is made.
- `task_by_task`: each change in the repair is handed in as a commit of its own, and the repair stays open until all are.
- `open_whether_running`: a repair is joined whether or not its builder is at work yet. With none open, a new one is made.
- `others_apart`: a change that could not be taken out cleanly, and one held for an arbiter's ruling, do not join.

Nothing is refused, so there is no escape.
