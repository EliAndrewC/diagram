A feature's time is booked by task and piece, compile time by what it compiled, and each figure says if work waited

- `time_by_piece`: `make where-time F=<feature>` books each gap between a session's events to one task and one piece of the work
  (model, tests, compile, gate, land, review and the rest). The task is the one the gap's call names, else the last named, else
  the one `make task-start` marked, else `-`. A tuning of the gate or the process reads this record first.
- `between_turns_apart`: from a session's `Stop` to its next prompt all time is a wait, never thinking: on work where a
  notification ends it or nothing has yet, on the GM where his prompt does within an hour, the GM away past an hour. A wait on work is booked, each second once, to the run in flight that held it.
- `compile_by_crate`: the build phases a run holds are its compile time, whatever the run, and the rest stays the run's own piece.
  `make task-time` lists each of a landed task's compiles with its crates and seconds.
- `noop_told`: a compile is told a no-op check, not a real build, by a span under `NOOP_BELOW_S` (1.0 s, a GUESS).
- `clock_read`: the time a task took, wherever a session writes it or tells it, is computed from recorded times (`make task-time`,
  `make where-time`, or one stamp less another), never typed from an estimate.
- `blocking_told_apart`: a report, checklist or audit entry that states time says of each figure which it is: the work waits on it, it
  runs beside the work, or that was not measured. Rows go by the blocking minutes, and the kinds are never added. Each report's kinds
  stand in `time_kind.rs` and are printed above its figures.

These are reports, and `clock_read` and `blocking_told_apart` are rules for whoever writes a figure. One thing is refused: a new
`l7r-gate measure` report in neither list of `time_kind.rs` fails the measure crate's test. Instead: add its row. There is no escape.
A figure that looks wrong is checked against the lines `make task-time` lists, and a misbooking is filed as a bug.
