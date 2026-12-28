## A builder's wait on its plan review: a fixed sleep, a written rule, or a refusal (2026-12-12, 477 T407 and T413; documented 2026-12-25, 528 T72)

- **Weighed**: builders sleeping a length of their own choosing, against a wait that ends as the reply lands, `make wait-reply
  FORM=plan-review`, named in their rules and brief.
- **Rejected**: the fixed sleep: over 151 plan reviews to 2026-12-12, 48 outlasted the reply, 4,636 s idle, median 116 s (477 T407's
  plan section, a script over the builders' transcripts).
- **Taken**: the wait on the reply, one of the four cuts the GM took up that day (477 T407).
- **Weighed**: the written rule alone, as 477 T407 left it, against a guard refusing the sleep.
- **Rejected**: the written rule alone: a builder could still improvise a fixed sleep, the rule and the brief saying it and no guard
  holding it (477 T407's plan section, "Found and left?").
- **Taken**: the guard, `review_waited_by_reply`, an operation of the builders' confinement guard, with `REVIEW_SLEEP_OK` (477 T413).
  Its task gives 477 T407's figures and no count of sleeps taken under the written rule.
- **Weighed**: which ident holds it, documented late: this one, `BUILDER_STOPS_READY_TO_LAND`, `WAIT_BOUNDED_BY_PRODUCER`,
  `CHECK_OUTLIVES_ITS_CALL` or `PLAN_REVIEWED_BEFORE_TICK`.
- **Taken**: this one, the same rule at another place: a wait goes by its event, not by a clock.
- **Rejected**: `BUILDER_STOPS_READY_TO_LAND`: its `review_awaited` lets a builder end its turn while the review is out and says
  nothing of a wait within the turn; the two share only the reader of the launch.
- **Rejected**: `WAIT_BOUNDED_BY_PRODUCER`: it says how a permitted wait ends, and this wait is not permitted.
- **Rejected**: `CHECK_OUTLIVES_ITS_CALL`: it is of a check's run, which the same command joins; a review is no run of the builder's.
- **Rejected**: `PLAN_REVIEWED_BEFORE_TICK`: it says when a review is owed, not how its reply is waited on.
- **Reopens**: a builder found idle past its review's reply by a wait the reading passes, or `REVIEW_SLEEP_OK` in above 10% of the last
  50 landed tasks (the share and the window a GUESS, as this decision's first entry has them).

## A pause that leaves a `tail` behind: let through, or refused (2026-12-23, commit 539975622d)

- **Weighed**: the rules on `sleep` alone, which sessions got round by pausing a loop on `read -t 5 < <(tail -f /dev/null)`, against
  refusing a `tail` that nothing ends.
- **Rejected**: the rules on `sleep` alone: each pass left a `tail` running for good, 42 of them found that day, taking 3.3 cores and
  the user's whole inotify allowance.
- **Weighed**: the pause that leaves nothing, `read -t 5 <> <(:)`, let through, or read as the `sleep` it is.
- **Rejected**: letting it through, for the reason why.md's `leaking_waits` gives.
- **Taken**: `leaking_waits`, its escape `DETACH_OK`, and the pause read as a `sleep`, made on the GM's word in no feature or task,
  the commit's message its one record.
- **Reopens**: a `tail` found running after its command in a shape the rule passes. Set here, no source giving one.

## `make owe` on a condition: waiting for it, or recording it alone (2026-12-25, 526 T20)

- **Weighed**: `make owe WHEN=<condition>` blocking until its condition holds, backgrounded as `make wait-for` is, against a call that
  records the item and returns.
- **Rejected**: the block: `make watchdog` reads the owed list's conditions since, and wakes the session for the same item, so one item
  woke it twice (the GM, RN-253, 2026-12-25).
- **Taken**: `waiter_backgrounded` for `make wait-for` alone.
- **Reopens**: an owed item whose condition held and that no watchdog said.

## How this decision is judged: the guard's counts alone, or a checklist run beside them (2026-12-25, S1646)

- **Weighed**: the count by event and case, as the first entry has it, against a checklist of seven items ruled by a second agent on
  figures a first one took.
- **Rejected**: the counts alone: they stood unread while the escapes passed the first entry's Reopens, and they say nothing of what
  an escaped wait is on.
- **Taken**: both, the checklist being `self-assessment.md`.
- **Measurements**: the run is `assessments/2026-12-25/`: two items met and five not.
  - Not met: 109 `poll-ok` and 9 `detach-ok` escapes in the span of the last 50 ticked feature tasks, or 10 over the last 50 standalone ones;
    745 of 1,754 `poll-ok` escapes in seven days looped on a harness task's own output; 15 of 20 sampled busy-wait refusals were waits; `POLL_CHECK_S` is
    still a GUESS; and the first entry's landed-task command counts main, five days behind develop.
  - Met: 95 of 566 busy-wait refusals (17%) were followed by a `POLL_OK` within two minutes; none of 1,426 plan reviews was slept through since the
    guard, against 48 of 151 outlasted before it.
- **Reopens**: the first entry's case is met by this run and is S1675's to weigh; the checklist itself, when one of its items is found to ask
  for the wrong figure, as `findings.jsonl` says of the first.

## 2026-12-28: S2069, `file_waits` reads a condition as the shell that runs it is given it

- **Weighed**: a further attempt after 212 FR-004, not enough because a plain bug: its steps drop the quotes round a path and leave the
  backslashes before them, so a `grep` on `\"$F\"` in a `bash -c "..."` string was no file read and its wait was refused. The two
  `grep` patterns taking a backslash, against the condition with one level of escaping taken off for each double-quoted string round it.
- **Rejected**: the patterns: `<` and `\$F` need the same, and two escaped strings would still be read as one, which let `[ -s \"$A\" ]
  && curl -s \"$B\"` through as a wait on a file.
- **Taken**: the levels taken off, by the count `WAIT_BOUNDED_BY_PRODUCER.clause_escaped` makes already.
- **Reopens**: a file wait in a quoted string refused, or a wait on something else in one that passes.

## A wait directly behind an opening quote: the sanitized form changed, or the guard's patterns (2026-12-28, S2070)

- **Weighed**: `every_session` says a string a shell runs from `-c` is judged, and `bash -c "until false; do sleep 5; done"` passed: the
  patterns took a loop word or a `sleep` only at a line's start or after a separator or a blank. The mend could be in the patterns, or in
  `strip_quotes`, turning a run string's quote marks into line ends.
- **Rejected**: `strip_quotes`: nine files outside this guard read its form, and its own tests hold the quote marks kept.
- **Taken**: the patterns, for the whole class: a quote mark, and a parenthesis or a backtick, which hid a loop the same way
  (`(until ...)`, `$(until ...)`). No rule changed.
- **Measurements**: 118,008 Bash calls in the transcripts of 2026-12-26 to 2026-12-28 held 214 with `sleep` and such an opening. Judged by the
  guard before and after, 91 changed, each a real wait: 64 let through before are now file waits made safe, 25 are refused, and 2 once only
  bracketed are refused. The other 123 were answered as before.
- **Reopens**: a wait in a string a shell runs that passes unread, or a quoted mention refused.

## A headless session's wait on its own workflow, and what the first entry's Reopens counts (2026-12-28, S1675)

- **Weighed**: a further attempt after commit 638b972aaf's hook, not enough because one line of
  `docs/process/procedures/close-out.md` told every close-out's builder to loop on its workflow's output under `POLL_OK`, which met
  the first entry's case on 2026-12-25. What such a session should do instead: that loop
  as it was; ending its turn; `make wait-for`; or `make wait-reply` with a form for a workflow.
- **Rejected**: the loop: an escape taken on instruction is routine, and hides the others. Ending the turn: a headless session is not
  woken by the notice. `make wait-for`: the guard backgrounds it, for a session the notice does wake.
- **Taken**: `workflow_waited_in_turn`, `make wait-reply FORM=workflow`.
- **Weighed**: refusing `POLL_OK` on a loop that reads a `/tasks/` path, for every session.
- **Rejected**: 19 of the 153 escapes since 2026-12-26 name such a path, most of them the main session's short waits on a filing or a
  measurement the GM was waiting for; too few to show what a refusal would do better.
- **Weighed**: the first entry's count, every escape in the span of 50 of main's ticks, against the builders' own escapes over 50 tasks
  landed on `develop`.
- **Rejected**: main's ticks: `main` is days behind, and a standalone task has no tick. Every escape: the main session and its helpers
  wait on the lane's runner and on other sessions, which is what the escape is for, and those alone passed the bound.
- **Taken**: ident.json's event trigger as it now reads, in place of the first entry's count; the 10% stands, a GUESS.
- **Rejected**: changing the page-session runner's printed wait (`rust/gate/crates/pages/src/runner.rs`), the one other place that
  prescribes `POLL_OK`: its queue is detached, so the harness cannot track it. 6 escapes gave its reason.
- **Measurements**: the guard log's `poll-ok` escapes from 2026-12-21T01:20Z to 2026-12-28, read whole: 1,897, of them 1,001 with the
  procedure's own reason, none of those since 2026-12-25. Builders' sessions with an escape, by spans of 50 landed tasks: 18 to 27 from
  2026-12-24T04:58Z to 18:26Z, of which at most 3 for any other reason; 0 in every span since 2026-12-26T03:34Z.
- **Reopens**: the trigger's case, or a headless session found looping on its own workflow, or ended while one ran.
