A task's box is ticked on `develop` once its work is there. A lane eject takes a red change's code off
`staging` by a revert and keeps its record. When the change had already been promoted, the next move of `develop` would carry the revert
over it: the code gone, and the box still saying done.

- `standing_revert_holds_snapshot`: the whole snapshot is held because `develop` moves to one commit, and that commit lacks the work.
  Nothing is ejected for it, as nothing is for a task id written on two lines, the hold this one was modeled on.
  - Whether `develop` holds the work is asked of its history, not of the box. A promotion whose tick failed is then held too, the code
    being there either way.
  - `specs/` is passed over because an eject leaves the record there as it was.
  - The lane no longer makes such an eject: a change `develop` holds is mended on top of `staging`. This hold stands
    behind that.
  - The limit: it knows a revert by the lane's own subject. Work that a hand-written revert, or a hand-in under any
    other subject, takes off `staging` is not seen. The rule was made for the lane's ejects; why no other revert is
    read is not recorded.
- `edited_file_read_by_lines`: the hand-in's own lines show whether its work is there, whatever else in the file was edited since.
  Missing blank lines are passed over, and a removed run is looked for together with the line on each side of it; why is not recorded.
- `later_repair_cancels`: a repair seldom puts the work back letter for letter, since it mends what was red. Read by its lines it looks
  like work undone.
  - A repair of one task cancels an eject that reverted several, so the others' work can leave `develop` with it. The task asked only that a
    repair of the reverted task cancel; why one of several is enough is unexplained.
  - The repair is known by its subject, the form hand-ins give it: all 60 repair subjects among `staging`'s last 3,000 commits had it
    (measured 2026-12-15). One without the form cancels nothing, so a misread holds `develop` and never moves it.
  - The difference is written down for a reader and judged by nobody.
- `said_once_a_state`: every hand-in makes a new snapshot, each held for the same files, and a line for each would wake the session with
  nothing new. The repair's progress is counted from the lines of the builders' log that name it, so that its brief and its
  hand-in are each said without a list of event names to keep up. The hour is a GUESS, taken from the lane's other stall lines.
