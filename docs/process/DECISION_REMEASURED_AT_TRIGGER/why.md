A decision made on a measurement goes on being followed after the work it measured has changed. Naming, with the decision, what would make
the measurement old lets a tool say so, where before someone had to remember.

- `trigger_says_when_owed`: the GM named two ways a decision grows old, by time and by the number of tasks landed. The other two kinds are
  the session's: a figure crossing a line, and an event for a decision that nothing countable makes old.
  - An event trigger satisfies the rule and is seen by no tool, so a decision that has no other kind is measured again only if someone
    meets its case. Most decisions are so.
  - How large a count or how late a day should be is each decision's own choice, recorded in its own files.
- `owed_not_refused`: the plan has the checker show what is due and refuse nothing. Why it stops nothing is unexplained, no source giving
  a reason. The cost is that a due decision can stay due.
  - A figure's target is left out of `make quick` because running it costs a run of its own.
  - A check of one change leaves the landings out because what they owe is no part of that change, and reading them takes seconds of
    processor time.
- `counted_from_last_measurement`: counted by day, a decision measured again would still owe that day's earlier landings. Moving its day
  past the measurement loses the day's later ones, which then fall in neither count. The commit is exact on any day.
  - A `base` is read only when it is hexadecimal, so that it is never taken for an option of git's.
  - A measurement recorded with no `base` does not clear a landings trigger. No tool says that the `base` is missing.
- `landing_is_a_ticked_box`: a box can be ticked by several commands, each with a commit subject of its own, and the change of the box is
  the one thing they all write. A reader of one subject missed most landings, so a trigger that waited for them never came due.
  - It is counted on `develop` because work is compared with that branch everywhere (`WORK_COMPARED_WITH_DEVELOP`).
