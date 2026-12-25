A feature's files grow with its tasks, and what tools and agents read whole then grows with them. History that sits in a feature's
directory can be read by mistake however the tools avoid it, so the count of tasks is held down and not only the size of each file.

- `task_cap`: the GM set 100 as a precaution, after two features of 600 and 179 tasks whose files had come to megabytes, until the process
  reviewer rules on it. That ruling may set another number, a cap on bytes in its place, or none.
  - A task moved in counts, and a done or withdrawn one counts, by the choice of the spec that built the cap, which gives no reason.
    A task moved out does not count, because it is its successor's.
  - A finding folded as a note under an open task (`make task-add FOLD_INTO=T<n>`) adds no task, so it passes in a full feature.
  - A count that cannot be read refuses nothing by this rule, since taking the task's id reads the same files and fails on them.
  - A feature that stood past 100 when the cap was made keeps its tasks and takes no more.
- `full_left_open`: the GM asks of a full feature only that it stop taking tasks. That it closes when its own tasks are done is read from
  his words, not said in them.
- `closed_takes_none`: a box filed there would never be seen, for the reason under `moved_only_at_close`, so the filing is refused and
  not only warned of. A feature is closed here by its `**Status**:` alone: one whose boxes are all ticked under an open
  status still takes a task.
- `moved_only_at_close`: a closed feature's directory is read by no live work, so its open tasks must leave it first. That the tool
  stays, for a close the GM asks for, is a choice of the spec, not his words.
  - The tool does not ask whether he asked: nothing refuses a move of a feature that is only full.
- `general_to_standalone`: such a feature is no one piece of work, and its cap, its successors and its shared files cost time without
  saying anything of the tasks in it. A held task stays, since the tree that works it names it by its old id.
- `successor_part_filled`: the 50, `TASK_FILL`, is half the cap, a GUESS. No source says why half. The most a successor is given is the
  lesser of the fill and 99, so that a larger fill cannot carry one to the cap. A queue entry's
  tasks are one handout, so they are not split between two features.
- `old_reference_followed`: the move rewrites the queue, the holds and the run list, but an old id also comes from a branch, a
  ruling, a record or a command someone types. The map stands
  outside every feature's directory so that no feature's close takes it away.
  - A map with a malformed line moves nothing for a reader, so that no guard or command fails on it; the move itself refuses to
    run on one, and refuses to write a line that would close a loop.
