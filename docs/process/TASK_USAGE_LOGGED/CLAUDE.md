What each task took in time, turns and tokens is logged as it finishes, by rule, beside the week's usage and its account

The log is `<git common dir>/l7r-events/usage/usage.jsonl`, one JSON line an entry, never committed. Its fields:
`rust/gate/crates/measure_usage/src/measure/usage_log.rs`.

- `logged_as_task_finishes`: a `make builder-done` that ends 0 adds one line naming its tasks, with the week's usage percentage and the
  tasks' turns and tokens up to then. A fix-up, a lane repair and a task found already built have theirs. A refused hand-in and one
  that only brings work onto `staging` (`ONTO_STAGING=1`) add none. A bundle is one line, its tasks not told apart.
- `spend_by_rule`: the line also says what they went on - each agent's part, the turns and tokens by activity, the minutes by
  category - read from the transcripts by fixed rules, never by an agent. Each second is booked once, the rest `unattributed`.
- `later_work_its_own_line`: work after the hand-in (a report, a close-out) is an `after` line holding that work alone, written by the
  memory sampler once the transcripts have stood still for 600 s (a GUESS), for two days after the task's last line (a GUESS). A
  repair or a fix round is a task of its own, its `for` naming the tasks it mended.
- `week_and_hours_logged`: the sampler adds a line without a task when an account's percentage moves, and one for each finished hour,
  its tokens by source and model, the coordinating session's among them.
- `account_never_email`: a line names the account whose week the percentage is of by its name and 8 characters of its id, never by its
  email.
- `unread_is_unknown`: a figure that cannot be read is the word `unknown`, never a guess or a zero, and a write that fails fails
  neither the hand-in nor the sampler.
- `filled_and_marked`: `make usage-fill` writes the lines that are missing from the transcripts that still stand, each marked `filled`,
  and names the tasks briefed with no finished hand-in.
- `reported_from_log_alone`: `make task-time-turns-and-tokens` reads this log and no transcript, and names each task or hour it lacks.

Nothing here refuses a call, so there is no escape.
