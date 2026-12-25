Builders and the lane run as processes of their own, so this line is where the GM sees what is under way. Most of its rules follow a time
he found it saying a thing twice, or counting work that was not at that stage or would not start.

- `said_once`: a running repair stood both beside the builders and in the phrase of the stage it held up, and the GM asked for one place.
  Why the phrase keeps it, and not the builders' part, is not recorded.
  - It stops at a repair the phrase reads as queued: its builder, if one is at work, is said by nothing else.
  - The rebuild of tools that both stages can see is said by promotion alone; another process's hold of the lane's tree is another
    rebuild, and is said.
- `one_stage_at_a_time`: a change that has not reached `develop` cannot be waiting for validation, and one that has is done with
  promotion, so a count in both told the GM of work that was not there.
  - `develop` is asked for the commit and not for the hand-in's ref, because a promotion leaves what it carried with no ref, and the
    count would lose it.
  - Where hand-ins pass no `staging` there is one queue, validation's. With validation off or held, an open batch's hand-ins count as
    queued there too, since nothing is working on them.
- `at_work_over_allowed`: the GM asked for this form in place of a count of build slots, and the reason is not recorded. A tree whose
  builder has stopped is left out because counting it hid that the tree stood empty.
- `outside_count_apart`: added to the rest, these builders made the line show more builders than the system allows.
  - The three kinds of fix are one sum because the GM asked for that form; the reason is not recorded. Each is still a field of its own
    for the template.
  - A repair given back to the session counts as a task's builder, since the limit bounds it.
- `queued_leaves_out_held`: the GM wants the number of tasks that will start with nobody lifting a hold. What waits on a held task is in
  effect held itself; what waits on a queued one is not.
  - A step of the session's own needs no builder, so it is not counted, and it holds nothing behind it.
  - The count can stand above what `make builder-next` offers: a wait that ends by itself, as an overlap with a held tree does, is not
    read as a hold.
  - With no run list, the ranking passes over every task that waits, so a chain behind a ready task is not counted there. No source weighs
    that difference.
- `words_in_template`: the GM wants to try a wording, a condition or a sum without a task for each. The template is Jinja because a
  small language of our own would need its parser and evaluator written, tested and kept. That the coordinating session edits it
  directly is `COORDINATOR_ONLY_ORCHESTRATES.other_writes`.
  - It stops at the words: a fact the code does not yet fill needs a task.
  - The last good template is kept, and not the last line, because a line kept as text would freeze its counts.
  - A field that the running build does not know reads as nothing, because the file may be newer than the build. `make status-line` names
    a misspelt one.
- `since_first_entry`: a red run is followed by a new snapshot of nearly the same changes, and its own time made work that had waited for
  hours look new. An ejected change left the stage, so the time it comes back is its entry.
  - Where no entry stands for any change of the set, the set's own time is given.
