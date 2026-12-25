What a task cost stood in its transcripts alone, which Claude Code deletes after 10 days, so where the time went, what the turns were
for and what spent the tokens could not be read back later. The log keeps it, and ties the week's usage to the work it went on.

- `logged_as_task_finishes`: a hand-in that ended 0 spent its tokens and ended, whatever it handed in; a refused one goes on. The line
  is written after the reply is made, so it can refuse nothing. It holds the task's whole up to its own second, not what came since the
  line before it, so of two hand-in lines of one task the last holds the first. A bundle's turns name no one task.
  - The code falls short here: a few hand-ins of the log's second and third days left no line, and why is not known. A fill writes them.
- `spend_by_rule`: only what can be tracked mechanically was wanted, so that the record costs no agent. The minutes are not those of
  `make task-time`: its minutes overlap where an agent works beside its builder, and these must sum to the wall time.
  - A turn has one activity, the first of a fixed order that one of its calls falls in; a turn that answers a refused or failed call is
    booked to that first. The table: `docs/process/measurement/part-2.md`, "What a turn was for".
- `later_work_its_own_line`: no hook runs when a builder or a close-out ends, so the sampler, which already runs beside them, looks.
  - The 600 s, `QUIET_S`, is a GUESS that lets a report of several turns be one line; one cut in two is two lines of the same sum.
  - The two days, `SWEEP_S`, are a GUESS: a close-out starts within hours of its hand-in. They also bound how many transcripts a look
    opens, the larger part of its time. A fill writes what comes later.
  - A task's cost is its last line without `after` plus the `after` lines that follow it. A repair copied under the task it mended would
    be counted twice, so `for` ties the two instead.
- `week_and_hours_logged`: hours with no hand-in, and work that is no task, spend the week too, and no task's line holds the coordinating
  session's tokens. An hour's line holds raw counts and no price, so that a changed price applies to old hours.
- `account_never_email`: two accounts take turns here, and a percentage means nothing without knowing whose. The user's usage hook files
  a reading under the account last logged in, though a session still on the other account may have made it, so a reading is given to the
  account whose week resets when it says. A name that is the opening of an email is written `unknown`.
- `unread_is_unknown`: a wrong account or percentage is worse than none, and a hand-in must not wait on the network or fail for a
  record. The account is read from the login token alone, since the account Claude Code's own state file names may be the one before.
- `filled_and_marked`: a filled line keeps the percentage of the line it stands in for, else has `unknown`, since today's would be false
  of that day. A hand-in run by another session shows in no transcript of the task's own; it is taken as finished where the task's commit
  reached `staging` within 1,800 s of the command, `HAND_IN_S`, a GUESS, since a long hand-in goes on in the background.
- `reported_from_log_alone`: a transcript may be gone, and the log is the record that lasts. A task named as missing can be filled in; one
  shown as zero would be believed.
