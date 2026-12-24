A tuning aimed by impression goes to the wrong place: the longest stretch of a log is often a wait, and the commonest line often did
no work. Each rule here takes out one such false reading.

- `time_by_piece`: the mark alone misbooks, since a session works on one task while another is marked, so the call's own words come
  first. A call that names several tasks names none, and the last named task is kept. Time before any task is known stays in
  the row `-` and is shown, not shared out. The same tables stand in `make feature-report`, so the two cannot disagree.
- `between_turns_apart`: other events fall inside a wait - a hook's line, a background agent's end - and cut it into pieces short
  enough to pass for thinking. A notification that wakes the session is a prompt too, so the woken turn's work is its task's again. The
  hour that parts the GM from the GM away is `IDLE_CAP_S`, 3,600 s, the cap past which the older reports call a gap idle; no source
  gives a reason for that figure. A wait on work is booked on to its run because a session hands its work out and waits,
  so one column of waiting would leave most of a window unexplained; a second no run holds stays `waiting on work`.
- `compile_by_crate`: a landing or a hook suite that compiles is compiling, so the split is made in every run and not in test runs
  alone. A build-slot wait inside a build is not compile: the build's span covers it, and the column is to hold only what ran. A
  lint pass is listed and counted as a compile, but its seconds stay with its run, since the event log gives a lint no
  category. The crates are those the check named; the crates cargo built under them are a count, not names. A build line
  tied to no run is counted in the footnote, never dropped.
- `noop_told`: every compiler call counts as a compile, so without this a check that found its crate fresh would read as work. Cargo's
  count comes first because the span errs both ways: a small crate can build in under a second, and a no-op can wait longer than
  one. The span decides only where cargo exited non-zero or named no artifact. `NOOP_BELOW_S` stands between a crate's
  no-op floor, 0.03 to 0.15 s, and a single crate's real rebuild, over 1 s in nine of ten. The rule moves a count alone: the minutes are
  the same whichever way a line is told.
