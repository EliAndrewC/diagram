A feature's time is booked by task and piece, compile time by what it compiled, and each figure says if work waited

- `time_by_piece`: `make where-time F=<feature>` books each gap between a session's events to one piece of the work (model, tests,
  compile, gate, land, review and the rest) and one task: the one the gap's call names, else the last named, else the one `make
  task-start` marked, else `-`. A tuning of the gate or the process reads this first.
- `parts_with_total`: a time put on record gives its phases and not its total alone. Phases, and not functions, which are profiled once the
  phase is known.
- `between_turns_apart`: from a session's `Stop` to its next prompt all time is a wait, never thinking: on work where a
  notification ends it or nothing has yet, on the GM where his prompt does within an hour, the GM away past an hour. A wait on work
  is booked, each second once, to the run in flight that held it.
- `compile_by_crate`: a run's build phases, less their waits on a build slot, are its compile time, whatever the run, and the rest stays
  its own piece. A build that runs on over several calls of its check is cut over them. `make task-time` lists each landed task's
  compiles with crates and seconds.
  `make builders-table` sets each task's compile requests beside the compiler runs they made.
- `noop_told`: a compile is told a no-op check, not a real build, by cargo's own count of the crates built, and by a span under
  `NOOP_BELOW_S` (1.0 s, a GUESS) only where the line has no count.
- `units_named`: a compile's line, a tool build's among them, also names each crate cargo built, its seconds, profile, features and
  content, whether the shared cache served it, and cargo's own reason for building it, a red build's too.
- `suspend_told`: a step's line in the event log holds `asleep`, the seconds of its span in which the machine was suspended, from 10 s on (a
  GUESS), and a Rust check says it in its output too. The wall clock counts a suspend and the monotonic clock does not.
- `clock_read`: a task's time, written or told, is computed from recorded times (`make task-time`, `make where-time`, or one stamp
  less another), never typed from an estimate.
- `research_waiter_named`: a page session's brief and a `research-pass` prompt say, on a line of their own, which task's next step waits on
  the result: `Blocks: <feature> T<n>`, `Blocks: standalone S<n>` or `Blocks: none`. `make page-session` refuses a brief listed at launch
  without it, and the research switch's guard such a dispatch; no escape, since `none` is always open. For a brief written for no one
  task, the general one, the start says it: `BLOCKS="<the same>"`, which the watchdog's alarm fills in. A continuation, and a brief a `then:`
  step prints, take the line of the session before them, and a resumed session keeps the one it was started with. The lane's own starts write
  the open task whose line or `waits-on:` field names the work.
- `blocking_told_apart`: a report, checklist or audit entry that states time says of each figure whether the work waits on it, it runs
  beside the work, or that was not measured. Rows go by the blocking minutes, and the kinds are never added. For a
  finished task no session works it out: `make task-time-turns-and-tokens` opens with the median task's table, and `T=<task>` prints one
  task's, a row a kind of work, with what held the task up and what ran beside it. A wait is named by what was waited for; idle time is in neither. A new `karo-gate measure`
  report in neither list of `time_kind.rs` fails a test. Instead: add its row to the list of kinds or, where it states no time, to the
  list of those that state none, never both. There is no escape.

A figure that looks wrong is checked against the lines `make task-time` lists, and a misbooking is filed as a bug.
