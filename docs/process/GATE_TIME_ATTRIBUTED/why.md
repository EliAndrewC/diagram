A tuning aimed by impression goes to the wrong place: the longest stretch of a log is often a wait, and the commonest line often did
no work. Each rule here takes out one such false reading.

- `time_by_piece`: the mark alone misbooks, since a session works on one task while another is marked, so the call's own words come
  first. A call that names several tasks names none, and the last named task is kept. Time before any task is known stays in
  the row `-` and is shown, not shared out. The same tables stand in `make feature-report`, so the two cannot disagree. The
  sessions read are those with a line in the feature's own event log between `SINCE` and `UNTIL`, the whole log where neither is
  given; no source gives a reason for that window. Their prompts and `Stop`s are read from every feature's log, since each is
  filed under whichever feature was active, and time in another feature's turn goes to the column `another feature`. A subagent's
  own call books no piece of its own: inside the session's turn its time is booked as what the session was doing, so that a
  builder's line does not cut the session's call in two. The agents' minutes stand in a table beside, since they ran in parallel
  with the session and with each other.
- `between_turns_apart`: other events fall inside a wait - a hook's line, a background agent's end - and cut it into pieces short
  enough to pass for thinking. A notification that wakes the session is a prompt too, so the woken turn's work is its task's again. The
  hour that parts the GM from the GM away is `IDLE_CAP_S`, 3,600 s, the cap past which the older reports call a gap idle; no source
  gives a reason for that figure. A wait on work is booked on to its run because a session hands its work out and waits,
  so one column of waiting would leave most of a window unexplained; a second no run holds stays `waiting on work`.
  With several runs in flight a second goes to one of them, since the wall clock has it once: a command of a named piece, then
  an agent, then any other command, then a monitor, last because nearly every `Stop` names one; the latest started breaks a
  tie.
- `compile_by_crate`: a landing or a hook suite that compiles is compiling, so the split is made in every run and not in test runs
  alone. A build-slot wait inside a build is not compile: the build's span covers it, and the column is to hold only what ran. A
  lint pass is listed and counted as a compile, but its seconds stay with its run, since the event log gives a lint no
  category. The crates are those the check named; the crates cargo built under them are a count, not names. A build line
  tied to no run is counted in the footnote, never dropped. The listing stops at landed tasks because it stands under each
  task's tables in `make task-time`, which reports the tasks landed in its window: the GM asked for the time of the tasks that had landed
  (`F451/request.md`, 2026-11-25, "the task time breakdown"). No source gives a reason for leaving an open
  task's compiles out.
- `noop_told`: every compiler call counts as a compile, so without this a check that found its crate fresh would read as work. The
  count comes first because the span errs both ways: a small crate can build in under a second, and a no-op can wait longer than one.
  A line has no count where cargo exited non-zero or named no artifact. `NOOP_BELOW_S` stands between a crate's
  no-op floor, 0.03 to 0.15 s, and a single crate's real rebuild, over 1 s in nine of ten. The rule moves a count alone: the minutes are
  the same whichever way a line is told.
- `units_named`: a count cannot say whether a crate was built again for a lost build, other features, a file's time or an edit, so 200 of
  the 264 minutes of 2026-12-25 that went on content already compiled could be laid to no cause. The seconds of crates that
  compile beside one another sum to more than the line's span, so shares are read from them and minutes from the span.
- `clock_read`: the GM plans by these figures, so a wrong one misleads him about what kind of task is affordable, not about one task
  alone. An estimate errs either way: of the two on record one ran half as long again as the clock, the other over three times. It
  covers a task's time, since both were that; no source says whether it reaches further. No check holds it: a typed figure looks
  the same as a computed one.
- `research_waiter_named`: only the one who starts research knows what waits on it, and a report with no word of it books 0.0 minutes, which
  reads as a finding. Of 417 page-session lines from 2026-11-22 to 2026-12-25 none had the line, and 1 of 142 `research-pass` dispatches
  did, though the research rules had asked for it since 2026-11-25: so a tool asks. A queue under way is not stopped for want of it.
- `blocking_told_apart`: builders, reviews and background runs overlap, so their summed minutes say nothing of what held a task up, and
  a cut in minutes that run beside the work saves no time. A figure nobody measured is said to be so, since a guess at its kind would
  mislead in the same way. Each report's kinds stand in `time_kind.rs` and are printed above its figures. The list covers the reports
  of `karo-gate measure`, which share one door, and `make review-cost` and `make test-times`, which have doors of their own. The lane's
  lines on what a batch or a snapshot took say themselves that those minutes ran beside the builders. Its other lines and the
  watchdog's are left out: they state how long something has stood, or its bar, an age and no cost. No check reads a
  checklist or an audit entry, and an entry written before the rule states its kinds when it is next audited. What makes a minute blocking is a decision of its own
  (`docs/process/process-decisions/part-3.md`, "What counts as blocking time").
- `parts_with_total`: a total says that a loop is slow and not where, and a phase that takes 5% of it is not worth tuning. Parts any finer
  would make the record too dear to take again.
