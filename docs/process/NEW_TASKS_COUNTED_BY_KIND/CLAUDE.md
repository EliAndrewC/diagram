New tasks are counted by where they came from, never as one number set against the tasks closed

- `regression_tagged`: a task for a defect that a landed change brought in names that change, `REGRESSES=<commit or task>` on
  `make task-add`. The regression rate counts those alone, per task landed in the same window.
- `undertagging_shown`: beside the rate stand the `[bugfix]` tasks that name a commit of the window and carry no such tag.
- `nothing_dropped`: a tag that cannot be read, or that names what the record cannot find, is listed as unclassified, and the rate is
  given a second time with those counted.
- `kinds_apart`: a figure of tasks opened against tasks closed says which kinds it mixes. Four are told apart so far: a regression; a
  finding at a landing that is no defect, such as lint; an old defect found nearby; and tasks a feature had planned to file. The
  process review may set others.
- `origins_backfilled`: which commit brought each bug that was mended is looked up afterwards, by `make bug-origins`, which catches up from
  its last run. No filing and no mend is asked for it.

**Escape**: none; nothing here refuses a filing. The kind of change a task makes is `BUILDER_PRE_REVIEW`'s mark, another thing.
