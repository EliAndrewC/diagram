A Stop's guards take under one second together, and each guard's seconds are kept where a slow one shows

It covers the hooks that run as a session's turn ends (`Stop`), and the timing of every guard of `l7r-guard`.

- `stop_under_a_second`: all the work of a Stop that asks no LLM takes under one second in total (`STOP_BUDGET_SECS`, the GM's figure),
  computing and waiting counted together, the user-level hooks' share with it. A test runs every Stop guard as one process and fails past
  the second. It is marked ignored, so only a run by hand that names `--include-ignored stop_budget` runs it.
- `llm_check_apart`: a Stop check that asks an LLM is outside that second and has a budget of its own. None runs at the Stop today.
- `other_hook_asked_why`: a hook of any other event that takes longer than a fraction of a second in total is asked why. The answer may be
  that it is worth it.
- `guard_seconds_kept`: each guard that decides a `Stop` or a `SubagentStop` leaves a row of its seconds in the guard log's
  `stop-timing.tsv`, and each part that a guard times leaves its own. A guard of another event leaves one only at or past one second
  (`SLOW_SECS`, a GUESS). Past 4 MiB (`ROLL_BYTES`, a GUESS) the file is moved over the one before it. A suite's run leaves no row, and a
  row that cannot be written is dropped.
- `whole_time_kept`: a `Stop`, a `SubagentStop` and a prompt also leave a row `(all)` on every call, their guards' seconds summed and a
  part counted once, within its guard.

**Asked, not refused**: nothing here stops a call or a push, so there is no escape. Instead: read the rows, find the slow guard or
part, and cut what it reads or waits on.
