A feature's files grow with its tasks. What agents were handed was measured flat all the same (2026-12-16, RN-199), but for `request.md`,
copied whole into each plan-review and arbiter bundle, 9 KB to 39 KB. The cap is a precaution: history that sits in a feature's directory
can be read by mistake however the tools avoid it, so the count of tasks is held down and not only the size of each file.

- `task_cap`: the GM set 100 as a precaution, after two features had reached over 600 and 179 tasks, the larger with files of
  megabytes, until the process
  reviewer rules on it. That ruling may set another number, a cap on bytes in its place, or none.
  - A task moved in counts, and a done or withdrawn one counts, by the choice of the spec that built the cap, which gives no reason.
    A task moved out does not count, because it is its successor's.
  - A finding folded as a note under an open task (`make task-add FOLD_INTO=T<n>`) adds no task, so it passes in a full feature.
  - A count that cannot be read refuses nothing by this rule, since taking the task's id reads the same files and fails on them.
  - A feature that stood past 100 when the cap was made keeps its tasks and takes no more.
- `standalone_named`: a builder can claim no successor, so a refusal that named only that left it nothing to run. On 2026-12-25 six
  builders of feature 528 left a fault they had found unfiled, in their reports alone: 528 and 527 both held 100 tasks and 527 named
  no successor.
  - A title's wait on a task of the feature is printed as `WAITS=`, since a standalone task is refused a bare `T07`.
- `full_left_open`: the GM asks of a full feature only that it stop taking tasks. That it closes when its own tasks are done is read from
  his words, not said in them.
- `closed_takes_none`: a box filed there would never be seen, for the reason under `moved_only_at_close`.
  A feature is closed here by its `**Status**:` alone: one whose boxes are all ticked under an open
  status still takes a task.
- `moved_only_at_close`: a closed feature's directory is read by no live work, so its open tasks must leave it first. That the tool
  stays, for a close the GM asks for, is a choice of the spec, not his words.
  - The tool does not ask whether he asked: nothing refuses a move of a feature that is only full.
- `general_to_standalone`: such a feature is no one piece of work, and its cap, its successors and its shared files cost time without
  saying anything of the tasks in it. The two names are the list of the plan that built the move. `make task-move` does not check for
  them; it refuses a task that is not a file of its own.
  - A held task stays so that the move does not break a builder's tree in flight. A move into a successor carries a held
    task with the rest, and why the two differ is unexplained.
- `one_task_moved`: the GM asked on 2026-12-25 for an easy way to move a standalone task into a feature, or the reverse; many tasks
  stand in features only because there were no standalone tasks when they were filed.
  - The old file is taken out and not marked withdrawn, since the feature goes on and the map says where the task went.
  - A held task is refused, because its builder's work would come back under the old id.
- `successor_part_filled`: the 50, `TASK_FILL`, is half the cap, a GUESS. No source says why half. The most a successor is given is the
  lesser of the fill and 99, so that a larger fill cannot carry one to the cap.
- `old_reference_followed`: the move rewrites the waits, the holds and the run list, but an old id also comes from a branch, a
  ruling, a record or a command someone types. The map stands
  outside every feature's directory so that no feature's close takes it away.
  - A map with a malformed line moves nothing for a reader, so that no guard or command fails on it; the move itself refuses to
    run on one, and refuses to write a line that would close a loop.
