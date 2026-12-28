What each task took in time, turns and tokens is logged as it finishes, by rule, beside the week's usage and its account

The log is `<git common dir>/l7r-events/usage/usage.jsonl`, one JSON line an entry, never committed. Its fields:
`rust/gate/crates/measure_usage/src/measure/usage_log.rs`.

- `logged_as_task_finishes`: a `make builder-done` that ends 0 adds one line naming its tasks, with the time, the week's usage percentage and
  its account, and reads no transcript. Ten minutes on, the memory sampler writes that line again, whole, with the tasks' turns and tokens
  up to the hand-in. A hand-in refused, or run with `ONTO_STAGING=1`, adds none.
- `spend_by_rule`: the whole line also says what they went on, by agent, activity and category of minutes, and what held the task up
  or ran beside it, read from the transcripts by
  fixed rules, never by an agent.
- `later_work_its_own_line`: work after the hand-in is an `after` line holding that work alone, written by the memory sampler. A repair
  or a fix round is a task of its own, its `for` naming the tasks it mended.
- `week_and_hours_logged`: the sampler adds a line without a task when an account's percentage moves, and one for each finished hour,
  its tokens by source and model.
- `account_never_email`: a line names the account whose week the percentage is of by its name and the first 8 characters of its id,
  never by its email.
- `unread_is_unknown`: a figure that cannot be read is the word `unknown`, never a guess or a zero, and a write that fails fails
  neither the hand-in nor the sampler.
- `filled_and_marked`: `make usage-fill` writes the lines that are missing from the transcripts that still stand, each marked `filled`,
  and names the tasks briefed with no finished hand-in.
- `reported_from_log_alone`: `make task-time-turns-and-tokens` reads this log and no transcript, and names each task or hour it lacks.

Nothing here refuses a call, so there is no escape.
