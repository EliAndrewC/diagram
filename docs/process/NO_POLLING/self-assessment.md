# NO_POLLING: self-assessment
<!-- PROCESS: NO_POLLING -->

- [ ] The escapes are the exception, not the routine
  evidence: the escapes logged in the span of the last 50 landed tasks, over 50, at most 10%, the landed tasks counted on the branch
  they land on now
  origin: ident.json's trigger; 211 `poll-ok` escapes in the 15 days to 2026-12-12 (measurements/results/2026-12-12T13-33-55Z)
- [ ] An escaped wait is on something the harness does not track
  evidence: of the last seven days' `poll-ok` escapes, the number whose loop reads a harness task's own output file (a path holding
  `/tasks/`), and that number under 10% of them (a GUESS)
  origin: history.md's first entry, whose Reopens names a wait let through that polls harness-tracked work
- [ ] A refused poll is given up, not run again under the escape
  evidence: of the last seven days' `busy-wait-loop` refusals, the share followed within 120 s by a `poll-ok` escape in the same
  directory, under 25% (a GUESS)
  origin: the written rule that was followed and then got round, history.md's first entry
- [ ] What the guard refuses is a poll
  evidence: twenty `busy-wait-loop` refusals of the last seven days, spread evenly over the list, each read whole, at least 18 of them
  a loop that sleeps while it waits (the bar a GUESS)
  origin: the eight false positives on quoted shapes, 164 FR-002
- [ ] The pace knob is set from recorded waits
  evidence: a measurement of the main session's waits that gave `POLL_CHECK_S` its value, with its date, and the `slow-poll` refusals and
  `slow-poll-ok` escapes logged since 2026-11-20
  origin: the GUESS on `POLL_CHECK_S`, 451 T16
- [ ] A builder no longer sleeps through its plan review
  evidence: the `review-sleep` refusals and `review-sleep-ok` escapes of the builder-confine guard since 2026-12-12, the escapes no more
  than 10% of the two together
  origin: 48 of 151 plan reviews outlasted by a sleep, 4,636 s idle, 477 T407
- [ ] The recorded measurement still measures
  evidence: each command of measurements/results/2026-12-12T13-33-55Z/commands.txt run again as written, its output today, and the date
  of the newest landed task it counts, no older than two days
  origin: `DECISION_REMEASURED_AT_TRIGGER`: a decision is measured again at its trigger, which needs a command that still runs

## What is wrong that no item covers?
