# NO_POLLING: self-assessment
<!-- PROCESS: NO_POLLING -->

- [ ] The escapes are the exception, not the routine
  evidence: the escapes logged in the span of the last 50 landed tasks, over 50, at most 10%, the landed tasks counted on the branch
  they land on now
  origin: ident.json's trigger; 211 `poll-ok` escapes in the 15 days to 2026-12-12 (measurements/results/2026-12-12T13-33-55Z)
  verdict: NOT MET
  short: 118 escapes over the last 50 landed tasks on develop = 236% (109 `poll-ok`, 9 `detach-ok`; no-poll `escaped` records
  from the 50th newest tick, 2026-12-24T19:05:55-05:00, to 21:17Z), against at most 10%; to the newest tick only, 99 = 198%. The
  count most lenient to the decision, standalone tasks included by the measurer's GUESS at their subjects, is still 10 over 50 = 20%.
- [ ] An escaped wait is on something the harness does not track
  evidence: of the last seven days' `poll-ok` escapes, the number whose loop reads a harness task's own output file (a path holding
  `/tasks/`), and that number under 10% of them (a GUESS)
  origin: history.md's first entry, whose Reopens names a wait let through that polls harness-tracked work
  verdict: NOT MET
  short: 745 of 1,754 `poll-ok` escapes of the 7 days (42.5%) have a loop that itself reads a `/tasks/` path (the text from the
  loop's keyword to its first `done`, or a variable assigned such a path), against under 10%. The method's stated limit, a loop cut
  short at an earlier `done`, can only undercount.
- [ ] A refused poll is given up, not run again under the escape
  evidence: of the last seven days' `busy-wait-loop` refusals, the share followed within 120 s by a `poll-ok` escape in the same
  directory, under 25% (a GUESS)
  origin: the written rule that was followed and then got round, history.md's first entry
  verdict: MET
  evidence: 95 of 566 `busy-wait-loop` refusals of the 7 days (16.8%) were followed within 120 s by a `poll-ok` escape in the same
  `cwd`, under 25%; 70 of 566 (12.4%) when the session must match too. Method: each `blocked/busy-wait-loop` record against any later
  `escaped/poll-ok` of the same `cwd`. Whether the escape is the refused command was not checked, so the share can only be over the true
  one for this window and shape.
- [ ] What the guard refuses is a poll
  evidence: twenty `busy-wait-loop` refusals of the last seven days, spread evenly over the list, each read whole, at least 18 of them
  a loop that sleeps while it waits (the bar a GUESS)
  origin: the eight false positives on quoted shapes, 164 FR-002
  verdict: NOT MET
  short: 15 of the 20 sampled refusals are a loop that waits (the measurer's A, exits on what it waits for or on a count), against at
  least 18. All 20 hold a loop with a `sleep`, but 5 wait for nothing: 1 is a test harness's writer, 15 paces search requests, and
  9, 16 and 20 sample a process a fixed 3 or 4 times. Sample: indexes round(i*565/19) of the 566 refusals in time order, each read.
- [ ] The pace knob is set from recorded waits
  evidence: a measurement of the main session's waits that gave `POLL_CHECK_S` its value, with its date, and the `slow-poll` refusals and
  `slow-poll-ok` escapes logged since 2026-11-20
  origin: the GUESS on `POLL_CHECK_S`, 451 T16
  verdict: NOT MET
  short: no measurement gave `POLL_CHECK_S` its value: it is 60 s and the source and the ident still call it a GUESS. The waits recorded
  on 2026-11-20 (451 research R5: checks every 60 s or 45 s, then sleeps of 300 to 1,500 s) are what the rule was made from, and
  history.md files the 60 as a GUESS beside them. The log gives 0 `slow-poll` refusals and 0 `slow-poll-ok` escapes for 2026-11-25 to
  2026-12-25; 2026-11-20 to 11-24 is past its 30 days.
- [ ] A builder no longer sleeps through its plan review
  evidence: the `review-sleep` refusals and `review-sleep-ok` escapes of the builder-confine guard since 2026-12-12, the escapes no more
  than 10% of the two together
  origin: 48 of 151 plan reviews outlasted by a sleep, 4,636 s idle, 477 T407
  verdict: MET
  evidence: 0 of 1,426 plan reviews with a reply time (1,178 builders) had a sleep-only call since the rule's commit
  (2026-12-13T03:50:43Z), and 0 s were slept past a reply, against 48 of 151 and 4,636 s at the origin; in the day before the commit
  16 reviews had one. Method: every builder transcript still kept, each review's launch to its reviewer's first `end_turn`, a copy of
  the guard's `only_sleeps`. The guard's log gives 0 `review-sleep-ok` escapes, so none got round it; the share of the two together is
  0 of 0, and the transcripts say why: no such sleep was tried. The rule can refuse one by its tests (`tests/sleep.rs` and the hook
  suite), which the measurer read and did not run. Not covered: a wait of another shape (see the open question).
- [ ] The recorded measurement still measures
  evidence: each command of measurements/results/2026-12-12T13-33-55Z/commands.txt run again as written, its output today, and the date
  of the newest landed task it counts, no older than two days
  origin: `DECISION_REMEASURED_AT_TRIGGER`: a decision is measured again at its trigger, which needs a command that still runs
  verdict: NOT MET
  short: the 5 commands ran, exit 0, but the newest landed task the git commands (4 and 5, branch main) count is of
  2026-12-20T20:15:10-05:00, 5 days old, against no older than two. On develop the same pattern's newest is
  2026-12-25T11:27:59-05:00, so the commands read the branch the work no longer lands on first.

## What is wrong that no item covers?

- The escape is not rising against its recorded baseline: 211 `poll-ok` escapes in the 15 days to 2026-12-12 (about 14 a day), 1,754 in
  the 7 days to 2026-12-25 (about 250 a day). Item 1 gives a share at one time; none asks for the count by day, or what changed on
  the day it rose.
- The escape is not written before any refusal: 1,754 `poll-ok` escapes stand against 566 `busy-wait-loop` refusals in the 7 days, and
  only 95 of those refusals were followed by an escape within 120 s in the same directory. Item 3 is MET while most escapes seem to be
  typed at the first try; an item should count the escapes with no refusal shortly before them in their directory.
- The trigger is measured in its own unit: ident.json's trigger is landed tasks WITH an escape above 10% of the last 50, while item 1
  divides escapes by 50, so it can pass 100%. Whether a standalone task is a landed task is unsaid too, and moves the figure from
  236% to 20%. An item should give the number of tasks with an escape, and name which tasks count.
- Every rule of the card fires or is shown able to: `slow_waits` has 0 refusals and 0 escapes in 30 days, and no item asks whether that
  is a rule obeyed or one that never matches. The transcripts answered it for `review_waited_by_reply` in this run (no such sleep was
  tried in 1,426 reviews); nothing has for `slow_waits`.
- A builder's wait on its plan review ends with the reply, whatever its shape: 497 of the 1,178 builders that launched a review since the
  rule ran neither `make wait-reply` nor a sleep-only call, and how they waited was not measured. history.md reopens the rule on a
  builder idle past its reply by a wait the reading passes, and the item counts sleep-only calls alone.
- The guard's other refusals are right as well: `detached-amp` (760) and `self-match-launch` (615) stand beside `busy-wait-loop` (707)
  in the recorded command's output, and only `busy-wait-loop` is sampled for false positives.
- The polling the decision was made to end costs less than it did: its origin is 10.9 of 31 minutes spent polling, and no item
  measures the time or the turns the escaped waits take now.
