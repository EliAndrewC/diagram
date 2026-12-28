## A written rule to background the gate, or a hook refusing the poll (2026-07-25, commit 638b972aaf)

- **Weighed**: the documented rule to background the final gate, against a PreToolUse hook refusing a `pgrep -f` on a literal
  pattern, any loop holding a `sleep`, and the `command`, `env`, `busybox`, `\` and `/bin/` or `/usr/bin/` forms of
  `sleep`, with `POLL_OK` for a wait on external state.
- **Rejected**: the written rule alone: the session followed it and then blocked on the gate anyway, the third control of the
  kind for the same reason.
- **Taken**: the hook, `busy_waits` and `disguised_sleeps`, for the reason why.md gives. A transcript profile of a 31-minute
  feature found 10.9 minutes (35%) spent polling two gates that had already finished: its `pgrep -f "make done"` matched its
  own shell, so both waits ran their full 351 and 401 s budgets against gates of 97 and 98 s.
- **Reopens**: the escapes used as routine (landed tasks with an escape above 10% of the last 50, the tasks by main's tick
  commits, the escapes in their span by `make guard-log GUARD=no-poll`), or a wait the guard let through found polling
  harness-tracked work; the share and the window a GUESS (483 T33).
- **Measurements**:
  - `measurements/results/2026-12-12T13-33-55Z/` - the guard's firings since 2026-11-28 by event and case (483 T33): 2,126, of
    them 681 refusals, 1,227 rewrites and 218 escapes (211 `poll-ok`, 4 `detach-ok`, 3 `cron-ok`) over 335 landed tasks; 3
    escapes in the span of the last 50 landed tasks, so at most 3 of the 50 tasks (6%) with an escape, under this entry's
    Reopens.

## A literal process pattern: refused, or bracketed for the session (2026-08-30, 164 FR-002)

- **Weighed**: the refusal that named the bracket form in prose, against rewriting the pattern to it.
- **Rejected**: the refusal: it already named the fix, and each firing cost the session a round trip to make it (164 research
  R3; `no-poll` fired 32 times of the 280 refusals, each a round trip, that R1 counted in six days).
- **Taken**: the rewrite, `patterns_bracketed`, after the refusals, for the reason why.md gives; the suite case red in first
  position (commit f8aee7d079).
- **Weighed**: matching the shapes as substrings, against matching invocations alone, heredoc bodies and quoted strings blanked,
  the string after `-c` kept.
- **Rejected**: substrings: the guard refused the command writing 164's own spec, which quoted the shape, the eighth false
  positive of that kind in the repository.
- **Taken**: invocations, `every_session`'s reading of the command, by the blanking the make-only guard had from 2026-08-25
  (commit c8002dd792). It kept the string after `-c` from the first, because an interpreter runs it.
- **Reopens**: a mention refused, or a loop hidden from the guard by the blanking.

## A backgrounded wait: refused, permitted whenever backgrounded, or permitted on a file read (2026-08-30, 165 FR-002)

- **Weighed**: refusing a backgrounded `sleep` loop as before; permitting any loop run in the background; permitting it only
  where its condition reads a file, in a closed form.
- **Rejected**: refusing it: it fired twice on 2026-08-30 on the harness's own documented shape, the only way to wait on a run
  detached with `setsid --fork` (164 research R5); 164 FR-002 left the change to the GM as one of what the guard forbids.
- **Rejected**: whenever backgrounded: the GM declined it in the message that chose the closed form, as usable as a general
  bypass (165 FR-002).
- **Taken**: the file read, `file_waits`, in the closed form why.md gives.
- **Reopens**: a needed wait the closed form refuses, or a wait on something else that passes it.

## The file wait's condition: read raw, or normalized; a foreground one refused, or backgrounded (2026-09-08, 212 FR-004)

- **Weighed**: the condition read raw, against normalized in stated steps.
- **Rejected**: raw: of the eight backgrounded log-watching waits on record, it refused seven, each the shape 165 permitted - a
  `|` inside a quoted regex read as a pipeline, `2>/dev/null` as an output redirect, and `[ -s f ] && grep -q x f` as no form.
- **Taken**: normalized in five steps, `file_waits` as why.md gives it; tighter than before, where `[ -f x ] && curl -sf
  https://h` passed on its first part.
- **Weighed**: refusing a foreground loop of the permitted shape, against returning it with `run_in_background` set.
- **Rejected**: refusing it: the refusal named the command that should have run, the same wait backgrounded, and a guard
  that names it runs it instead (212's audit; one of the eight log-watching waits on record was issued in the foreground).
- **Taken**: returning it backgrounded, told that its output arrives as a notification, for the reason why.md's `file_waits`
  gives.
- **Reopens**: a qualifying wait still refused, or a backgrounded rewrite the session did not expect.

## `POLL_OK`: past the corrections, or past the wait alone (2026-09-08, commit 7cb721e11f)

- **Weighed**: the escape skipping the self-match correction, as it did, against correcting the pattern on the escaped path too.
- **Rejected**: skipping it: an escaped waiter on a detached page-check carried a literal `pgrep -f`, matched its own shell and
  looped for hours on a gate that had finished in 7 s.
- **Taken**: `escape_still_corrects`, ruled by the GM the same day in no feature, task or dated rulings file, the
  commit's message its one record; every literal pattern bracketed, not the first, and both
  firings logged (`poll-ok`, `escaped-self-match`).
- **Reopens**: an escaped wait that a correction breaks.

## A wait on a make run: bracketed, or scoped to the asking tree (2026-09-28, commit 937960da3b)

- **Weighed**: the bracket form alone, against counting only the asking tree's runs.
- **Rejected**: the bracket alone: a bracketed `[m]ake done` matched other sessions' gates and held a waiter six hours past its
  own failed gate.
- **Taken**: `make_waits_scoped`, approved by the GM that day in no feature, task or dated rulings file, the commit's
  message its one record; 12 suite cases, red without it.
- **Reopens**: a make wait in the asking tree that `own-make` misses.

## A make wait's count: any process naming the run, or make itself (2026-09-30, commit 535223b811)

- **Weighed**: `own-make` counting every process in the asking tree whose command line holds `make <target>`, a target with a
  path left bracketed and not scoped, against counting only a process whose first argument is make, a target with a path
  scoped too.
- **Rejected**: the old count: a waiter that launched `setsid nohup make map GEN=pool/...` and waited on it in the same command
  counted its own launching shell, in the asking tree, as the run, and waited four hours past a roll that had finished.
- **Taken**: `make_waits_scoped` as why.md gives it, approved by the GM that day in no feature, task or dated rulings
  file, the commit and `_own-make.sh`'s comment its record.
- **Reopens**: a make run in the asking tree whose first argument is not make, missed.

## A periodic report: a backgrounded watcher, or a cron; a `sleep` anywhere, or in a loop (2026-09-30, 295 items 5 and 7)

- **Weighed**: a periodic report kept as a backgrounded watcher, as the session wrote it (`POLL_OK='hourly progress report on
  ...' bash watch.sh 3600`), against a cron.
- **Rejected**: the watcher: it loses its schedule across a usage-limit window (295 item 5).
- **Taken**: the cron, `periodic_reports`, refused with the exact `CronCreate` call and `CRON_OK` (295 FR-006), for the reason
  why.md gives.
- **Weighed**: a `sleep` anywhere in a command holding a loop, against one inside the loop.
- **Rejected**: anywhere: a command with a `for` loop and an unrelated `sleep 1` before it was refused (295 item 7).
- **Taken**: a `sleep` inside a loop, `busy_waits`.
- **Reopens**: a periodic report that passes as an event wait, or an event wait refused as a report.

## A detached make or cargo run: let through, or refused unless a `wait` covers it (2026-11-20, 451 T15)

- **Weighed**: runs detached inside one call left to the session, against refusing them where no `wait` covers the job.
- **Rejected**: leaving them: since 2026-11-12, 2 such runs had no `wait`, T225's two `make static`, sitting untracked (451
  research R4).
- **Taken**: `untracked_runs`, with `DETACH_OK`, plan D12; `nohup`, `setsid` and `disown` read at a command position only,
  since R4's third hit was no run but `setsid` as a word of a `for` list. Of R4's five waits re-read, three bare `wait` and one `wait
  $!` pass as written.
- **Rejected**: following `P=$!; ... wait $P` to its job: more parsing for one observed run; the plan review's fix named the
  three covering forms (plan D12).
- **Reopens**: a needed detached run the covering forms refuse, or a detached run that passes them.

## A main-session wait's pace: free, or bounded by a knob (2026-11-20, 451 T16)

- **Weighed**: leaving a permitted wait's checks to the session, against refusing one that checks less often than a knob.
- **Rejected**: leaving them: every main-session wait in the window was a `POLL_OK` loop checking an agent's output every 45 or
  60 s and, when it had not grown, sleeping 300 to 1,500 s more before calling the agent idle (451 research R5).
- **Taken**: `slow_waits`, the longest `sleep` in the loop over `POLL_CHECK_S`, main session alone, `SLOW_POLL_OK`, plan D13;
  `POLL_CHECK_S` (60) a GUESS, FR-008's knob.
- **Reopens**: the main session's waits, as FR-004's data records them, setting a different knob; or an idle agent missed
  under it.

## A detached cargo run by its path: the bare name alone, or every spelling (2026-11-27, 451 T306)

- **Weighed**: `untracked_runs` reading cargo by its bare name alone, against every spelling, by its path or behind a `\`.
- **Rejected**: the bare name alone: `~/.cargo/bin/cargo build &` detached past the guard, red first (451 plan, T306-D3).
- **Taken**: every spelling, one pattern, for the reason why.md's `untracked_runs` gives; 213 cargo runs by path in the week
  of 2026-11-20 to 27, none detached.
- **Reopens**: a detached cargo spelling the pattern misses, or a run by path it refuses wrongly.

## The guard's other waits: in this decision, or `WAIT_BOUNDED_BY_PRODUCER`'s (2026-12-12, 483 T33)

- **Weighed**: one decision for everything `no_poll_hooks.rs` does, against splitting at the wait's end; both idents carried
  the same guard-table row from 481 T06.
- **Rejected**: one decision: `WAIT_BOUNDED_BY_PRODUCER` already stands for every permitted wait ending, bounded by its
  producer, its proof of life ruled by the GM on 2026-09-12 (227 FR-009, built as 227 T09), and a second home for the same
  rule could drift from it.
- **Taken**: the split, `producer_elsewhere`; feature 295's fixes to the finished-run guard, the review-round guard and the
  page-session runner, carried in the same row, belong to those guards and are not this decision's.
- **Reopens**: a change to the guard that one of the two decisions cannot hold alone.

## A conditional waiter: spawned by `make owe`, or the call itself, backgrounded (2026-12-12, 477 T397)

- **Weighed**: `make owe WHEN=<condition>` spawning a waiter process, against the call blocking as the waiter, as `make
  wait-for` does, a foreground one backgrounded by this guard.
- **Rejected**: a spawned waiter: only a `run_in_background` Bash call's exit wakes the session, so it would wake nothing (477
  T397's plan section reads the waiter the task line names as the call itself, which blocks, not a process it spawns; the
  GM's redesign, RN-188).
- **Taken**: `waiter_backgrounded`, for the reason why.md gives.
- **Reopens**: a foreground waiter left holding the turn, or a call backgrounded that returns at once.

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
