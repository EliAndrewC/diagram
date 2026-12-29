What each task took in time, turns and tokens is logged as it finishes, by rule, beside the week's usage and its account

The log is `<git common dir>/karo-events/usage/usage.jsonl`, one JSON line an entry, never committed. Its fields:
`rust/gate/crates/measure_usage/src/measure/usage_log.rs`.

- `logged_as_task_finishes`: the memory sampler adds one line for each `make builder-done` that ended its tasks, read from the pool's log at its next
  sample, with the hand-in's time, the week's usage percentage and its account; the hand-in itself writes none. Ten minutes on it writes
  that line again, whole, with the tasks' turns and tokens up to the hand-in. A hand-in refused, one run with `ONTO_STAGING=1` and one that
  only waits on another task add none.
- `spend_by_rule`: the whole line also says what they went on, by agent, activity and category of minutes, and what held the task up
  or ran beside it, read from the transcripts by
  fixed rules, never by an agent.
- `later_work_its_own_line`: work after the hand-in is an `after` line holding that work alone, written by the memory sampler. A repair
  or a fix round is a task of its own, its `for` naming the tasks it mended.
- `week_and_hours_logged`: the sampler adds a line without a task when an account's percentage moves, and one for each finished hour,
  its tokens by source and model, the short reads that a hook or a report asks of `claude -p` among them.
- `account_never_email`: a line names the account whose week the percentage is of by its name and the first 8 characters of its id,
  never by its email.
- `unread_is_unknown`: a figure that cannot be read is the word `unknown`, never a guess or a zero, and a write that fails fails
  neither the hand-in nor the sampler.
- `filled_and_marked`: `make usage-fill` writes the lines that are missing from the transcripts that still stand, each marked `filled`,
  and names the tasks briefed with no finished hand-in.
- `reported_from_log_alone`: `make task-time-turns-and-tokens` reads this log and no transcript, and names each task or hour it lacks.

Nothing here refuses a call, so there is no escape.
