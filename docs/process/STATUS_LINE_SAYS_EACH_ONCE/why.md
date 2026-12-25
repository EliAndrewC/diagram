Builders and the lane run as processes of their own, so this line is where the GM sees what is under way. Most of its rules follow a time
he found it saying a thing twice, or counting work that was not at that stage or would not start.

- `said_once`: the GM's rule; no further reason is recorded. Why the phrase keeps a repair, and not the builders' part, is not recorded.
  - It stops at a repair the phrase reads as queued: its builder, if one is at work, is said by nothing else.
  - The rebuild of tools that both stages can see is said by promotion alone, and why by that stage is not recorded; another
    process's hold of the lane's tree is another rebuild, and is said.
- `one_stage_at_a_time`: a change that has not reached `develop` cannot be waiting for validation, and one that has is done with
  promotion, so a count in both told the GM of work that was not there.
  - `develop` is asked for the commit and not for the hand-in's ref, because a promotion leaves what it carried with no ref, and the
    count would lose it.
  - Where hand-ins pass no `staging` there is one queue, validation's. With validation off or held, an open batch's hand-ins count as
    queued there too, since nothing is working on them.
- `at_work_over_allowed`: the number allowed was 8 on 2026-12-25, the GM's setting of the day before; the example's 6 is only an example. A
  tree whose builder has stopped is left out because counting it would hide that the tree stands empty.
- `outside_count_apart`: added to the rest, these builders made the line show more builders than the system allows.
  - Each of the three kinds of fix in the sum is still a field of its own for the template.
  - A light builder is outside the number because that bounds compiling (`MEASURED_MAX_BUILDERS.light_counted_apart`).
  - A repair briefed, by the lane's runner or by hand, stands after the plus. One the runner gave back to the session, with no brief of
    it since, counts as a task's builder.
- `queued_leaves_out_held`: the GM wants the number of tasks that will start with nobody lifting a hold. What waits on a held task is in
  effect held itself; what waits on a queued one is not.
  - A step of the session's own needs no builder, so it is not counted, and it holds nothing behind it.
  - The count can stand above what `make builder-next` offers: a wait that ends by itself, as an overlap with a held tree does, is not
    read as a hold.
  - With no run list, the ranking passes over every task that waits, so a chain behind a ready task is not counted there. No source weighs
    that difference.
- `words_in_template`: the GM wants to try a wording, a condition or a sum without a task for each. It is Jinja so that conditions and
  sums change with no task. That the coordinating session edits it
  directly is `COORDINATOR_ONLY_ORCHESTRATES.other_writes`.
  - It stops at the words: a fact the code does not yet fill needs a task.
  - The last good template is kept so that the counts go on changing while the file is broken.
  - A field that the running build does not know reads as nothing, because the file may be newer than the build. `make status-line` names
    a misspelt one.
- `since_first_entry`: a red run is followed by a new snapshot of nearly the same changes, and its own time made work that had waited for
  hours look new. An ejected change left the stage, so the time it comes back is its entry.
  - Where no entry stands for any change of the set, the set's own time is given.
- `busy_day_said`: each turn reads the session's whole context again, and nothing counted the turns, so the GM found the session "really
  chatty" by scrolling (2026-12-24).
  - 300 parts the days: by this count 2026-12-18 to 12-22 took 233, 280, 286, 246 and 255 turns, and the two days before he spoke 529 and
    654. The busiest ordinary day is 14 under it, so an ordinary day may pass it now and then.
  - It wakes nobody, because each wake would be one more turn.
  - The line no longer shows it. The GM reads the line for the work under way, and wants the count kept for the tools and for
    another day's template.
  - A turn is whatever starts the model: a message, the end of a command or an agent, a hook's notice, a Stop held and sent back,
    another session's message, or the session's own scheduled check. A notice taken in while a turn runs starts none.
  - A day is the machine's local day. With no watchdog running the count stands still, and catches up when one starts.
  - The words are those of the session's text, no thought and no command. A turn that a held Stop sends on stays with whoever started it,
    and a turn that the GM writes into is theirs from there.
