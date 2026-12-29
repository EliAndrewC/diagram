A Stop's guards take under one second together, and each guard's seconds are kept where a slow one shows

It covers the hooks that run as a session's turn ends (`Stop`), and the timing of every guard of `karo-guard`.

- `stop_under_a_second`: all the work of a Stop that asks no LLM takes under one second in total (`STOP_BUDGET_SECS`, the GM's figure),
  computing and waiting counted together, the user-level hooks' share with it. A test runs the shipped guard's Stop as one process and
  fails past the second. It is marked ignored, so only a run by hand that names `--include-ignored stop_budget` runs it. `GUARD=<path>`
  has it ask another built guard.
- `llm_check_apart`: a Stop check that asks an LLM is outside that second and has a budget of its own. None runs at the Stop today.
- `other_hook_asked_why`: a hook of any other event that takes longer than a fraction of a second in total is asked why. The answer may be
  that it is worth it.
- `guard_seconds_kept`: each guard that decides a `Stop` or a `SubagentStop` leaves a row of its seconds in the guard log's
  `stop-timing.tsv`, and each part that a guard times leaves its own. A guard of another event leaves one only at or past one second
  (`SLOW_SECS`, a GUESS). Past 12 MiB (`ROLL_BYTES`, a GUESS) the file is moved over the one before it. A suite's run leaves no row, and a
  row that cannot be written is dropped. Where the guards of another event took a second together, each that took a tenth of one
  (`ROW_SECS`, a GUESS) leaves its row, so that a wait spread over several is still named. A row of a tool's event names the tool.
- `whole_time_kept`: a `Stop`, a `SubagentStop` and a prompt also leave a row `(all)` on every call, their guards' seconds summed and a
  part counted once, within its guard.
- `prompt_reads_after`: a prompt waits for no git run and no reading of the whole transcript to say what is owed. Each prompt and Stop of
  the coordinating session starts those readings beside itself, and a prompt takes the last ones kept. It makes them itself only where the
  ones asked for have not come in 10 minutes (`LOST_S`, a GUESS).
- `stop_reads_kept`: a Stop goes by the same kept readings to say which owed items' conditions hold, and makes them itself in that same case
  alone. It reads the owed list and the clock itself, so an item closed is not named and one due by its date is.
- `slow_hook_said`: the coordinator's watchdog reads how long each hook ran and has one past 3 seconds (the knob
  `LANE_WATCHDOG_HOOK_S`, a GUESS) filed with its slowest step, waking nobody (`COORDINATOR_KEPT_AWAKE.filing_wakes_nobody`): a note in the
  open task that names the step, or a task. A cause, an event with its tool and that step, is filed once 3 of its slow runs (`SLOW_N`, a
  GUESS) in a day are 5% or more of its runs (`SHARE`, a GUESS) or took 200 seconds together (`DAY_LOST_S`, a GUESS), a run in a stall of
  the machine left out. One prompt of 10 seconds (`PROMPT_S`, a GUESS) is filed at once. It is filed again only after a day (`QUIET_S`, a
  GUESS) without one. What is under both is counted in `make watchdog-report`. No lane hold silences it.
- `stall_recorded`: a slow run is a stall's where the memory sampler shows the disk at 30% or more (`IO_FULL`, a GUESS) or memory at 10%
  (`MEM_FULL`, a GUESS) while it ran, or, with no sample, where another session's hook was slow too. Each stall is a line of `stalls.jsonl` in
  the lane's directory, with its hooks and what the machine was doing. `make watchdog-report` counts them, and none wakes the session.

**Asked, not refused**: nothing here stops a call or a push, so there is no escape. Instead: read the rows, find the slow guard or
part, and cut what it reads or waits on.
