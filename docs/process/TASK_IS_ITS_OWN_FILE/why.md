Tasks that share a list and a plan file conflict when two are filed at once, though neither has to do with the other.

- `one_file_a_task`: two filings that each add a file change nothing in common, so nobody has to merge them.
  - The name is the id alone because a title changes. A name that held the title would change with it, and every reference to the old
    name would be stale; symlinks or automatic updates could mend that, at a cost the bare id does not have.
  - The rule stops at the filing tool. A list of tasks written into `tasks.md` by hand is taken as lines, and no check refuses it: that is
    how most tasks filed as lines since the default changed came to be (`measurements/`).
  - A note filed too late under a task that is a line becomes a line at that task's tick, as its host is one.
- `standalone_task`: a feature is for work with a real goal and an end. General improvements have neither, so a spec and a task cap would
  be overhead for them. The word is "task" and not "ticket", which could mean a feature or a task.
  - The tools take the folder of the open standalone tasks as if it were a feature, so one road works both kinds. No listing of the
    features holds it.
  - Until the one move, the open general work stands in the follow-up features, and the lane's own faults are still filed there.
- `header_fields_read`: the header is there so that tools can pick out what kind of task a file is, and what it waits on, without reading
  its prose. Ignoring what is unknown lets a field be added before any tool uses it.
  - The end line is looked for within a bound, or a file with no end line would have its whole text read as fields. The 40, `HEADER_LINES`,
    is a GUESS at some three times the fields a filing can write.
  - A bare number is refused in a field that names a task, since 118 could be a standalone task, a feature's or a feature.
- `type_owed`: the type is there to pick tasks by, and one task without it is missed by every such pick.
  - It starts at the move because the move labels every open task; before it, most have no type and could not be held to one.
  - A tool that files a task cannot be asked, so it takes the type its line's signs show, or one set for that tool. Where a tier review's
    finding shows none, it is not filed, and its reader is given the command.
  - A line from a tree cut before the move, with no sign, lands without a type and is listed as malformed: refusing it would hold a
    landing with nobody to ask, and a guessed type would look right.
- `malformed_reported`: a task dropped from a list because its file does not read is work nobody knows is open.
  - A known field given twice is malformed, since no tool could tell which value was meant.
- `line_still_read`: over a thousand open tasks were lines when the default changed, and they are to move once, by a script, at a quiet
  moment. Until then a tool that read one form alone would miss half the work.
