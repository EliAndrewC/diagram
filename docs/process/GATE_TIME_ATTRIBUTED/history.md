## 2026-08-27 - a task's time is computed, not typed

- **Weighed**: a task's elapsed time typed at its close, against computed from its recorded start.
- **Taken**: computed, `clock_read`, for why.md's reason (133 T32, which had recorded about 45 minutes where the transcript's clock
  gave 12.5; 133 T11 had written 17 for 11). The GM's words on the wrong figure are in
  `specs/503-top-level-tidy/rulings-2026-08-27.md`: they ask for a breakdown, and the rule is the session's. It stood in
  `docs/process/iteration-loop/part-2.md` alone until 516 T76 made it a rule here.
- **Reopens**: an estimated time found recorded as a clock's in more than 4 of the last 200 landed tasks (2%, a GUESS).

## 2026-10-18 - where a feature's time went is one command

- **Weighed**: a step-back's hand-made script, against a make target that prints its tables; and the time between turns booked by
  the gap's length, against a column of its own.
- **Taken**: `make where-time`, and `between_turns_apart` (385 T77, plan D96; the GM's approval in 385 amendment 8). The script had
  booked one task 224 minutes, about 80 of them an overnight stall cut up by hook events and booked as thinking.
- **Rejected**: telling waiting from idle inside that column; D96 did not try to, and left it to the agents table.
- **Reopens**: a misbooked wait filed as a bug in more than 4 of the last 200 landed tasks (2%, a GUESS).

## 2026-10-19 - the task named by the work, and the wait by what ends it

- **Weighed**: booking a gap to the marked task, against the task its call names; and one between-turns column, against three.
- **Taken**: `time_by_piece`'s order of call, last named and mark (385 T89, plan D110), for why.md's reason; and
  `between_turns_apart`'s three classes by the prompt that ends the wait (385 T90, plan D111). Answers RN-121 with `time_by_piece`.
- **Reopens**: a gap booked to a task its call does not name, filed as a bug in more than 4 of the last 200 landed tasks (2%, a GUESS).

## 2026-11-21 - compile split out of every run

- **Weighed**: splitting compile out of test runs alone, against out of any run; and tying a build line to its
  run by make target alone, against by target or task.
- **Taken**: any run, `compile_by_crate`, for why.md's reason; and target or task: of 984 compile phases 567 (60.9 min) matched no run's
  target, and 170 (12.1 min) no run once the task tied too, measured 2026-11-21 (451 T08's plan section, in
  `specs/451-time-retro-and-efficiency/archive/plan-done/006-T08-T55.md`).
- **Reopens**: compile minutes tied to no run, shown in the footnote, past a tenth of the compile minutes in more than 20 of the
  last 200 landed tasks (10%, a GUESS).

## 2026-11-21 - a wait on work booked to its run

- **Weighed**: a wait on work left as one column, against booked to the runs the session's `Stop` names in flight; and, with
  several in flight, which one takes a second.
- **Taken**: the run in flight, `between_turns_apart`, one run a second, by rank, for why.md's reasons (451 T09, whose line
  gives neither the rank nor its reasons).
- **Reopens**: a wait booked to the wrong run, filed as a bug in more than 4 of the last 200 landed tasks (2%, a GUESS).

## 2026-11-27 - what a compile is, and which did work

- **Weighed**: counting builds alone, against every compiler invocation; and counting every one alike, against telling the no-op
  checks apart by their span.
- **Taken**: every invocation, each listed with its crates and seconds under its task (`compile_by_crate`), and a no-op told by a span
  under `NOOP_BELOW_S`, a GUESS (`noop_told`; 451 T522, on the GM's question about one task's compiles and test runs). The spans it was
  set from are the first line of `measurements.jsonl`. Answers RN-142 with `compile_by_crate`. Answers RN-142 with `noop_told`.
- **Reopens**: the share of landed tasks the next entry, "cargo's word before the span", states.

## 2026-11-27 - cargo's word before the span

- **Weighed**: the span as the only sign, against a count written by the check from cargo's own messages.
- **Taken**: in the code, the count first and the span where there is none (451 T528), for why.md's reason. No ruling approving
  it was found, so `noop_told` stood as decided, by the span, until the 2026-12-24 entry. Answers RN-143 with `noop_told`.
- **Reopens**: the count and the span disagreeing on more than a tenth of a task's compile lines in more than 20 of the last 200
  landed tasks (10%, a GUESS). The threshold in `docs/process/audits/compile-noop-threshold.md`, one in ten of a day's compile
  lines, was passed on 4 of the 7 days from 2026-12-17, nearly all of them slow no-ops; 522 T65 restated the audit (the last entry).
- **Measurements**:
  - `measurements/results/2026-12-24T07-11-10Z`: of 29,872 compile lines, 747 had no count, all of failed runs, 20 of them under 1.0 s; of the 29,125 with one, 2,773
    disagreed with the span (9.5%).

## Where the code and the text disagreed at the close-out (522 T04, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `Ran.worked` in `ran.rs` (523 T04): `self.said.unwrap_or(self.t1 - self.t0 >= NOOP_BELOW_S)` takes cargo's count first and the span only where a line has no count.
- **Taken**: the text stands, decided before the conversion ("a no-op check told from a real build by its span"), and the code is to follow, filed as 523 T04.
  Superseded by the 2026-12-24 entry below: the code's order stands, and the text follows it.
- **Rejected**: the text brought to the code: it would accept what the faults do: the `N that compiled` count differs from the decided rule wherever count and span disagree, the minutes unchanged.
- **Reopens**: the share of landed tasks the entry above, "cargo's word before the span", states.

## 2026-12-24 - the span kept for the lines cargo gives no count

- **Weighed**: `NOOP_BELOW_S` kept for the lines with no count, against retired for cargo's count alone, once its audit's threshold was
  passed (522 T65).
- **Taken**: kept, and the audit restated to measure those lines alone: the old threshold compared the span with the count where the
  count decides already. The coordinating session ruled the same day that the code's order, count first, stands and the card follows
  it (523 T04; the card and why.md say so since S51).
- **Rejected**: retiring it: a failed run gives no count, so its lines would all be told work or all no-ops.
- **Reopens**: more than a tenth of a task's compile lines with no count in more than 20 of the last 200 landed tasks (10%, a GUESS), or
  any line with no count of a run that exited 0.
- **Measurements**:
  - `measurements/results/2026-12-24T13-48-19Z`: 747 of 29,872 compile lines had no count, 50 to 210 a day (1.7 to 4.4%), none of a run that exited 0,
    20 under 1.0 s.

## Minutes the work waits on: summed with the rest, or told apart (2026-12-23, 516 T27)

- **Weighed**: each report stating a sum, as all but `make task-time` and `make measure-compare` did, against each figure saying its kind,
  after the GM was given a conclusion drawn from mixed sums, that reviews of plans cost 10 to 14 hours a day, where the wait for one had
  a median of 1.0 minute, though a note of 2026-11-28 had warned of them (RN-243, RN-036).
- **Taken**: `blocking_told_apart`, the GM's ruling (516 T27, RN-243), for the reason why.md gives: one list of the reports and one
  place that prints it, with a test that a new report is in it (commit c4ab3ddc9a). Answers RN-036 with `blocking_told_apart`.
  Answers RN-122 with `blocking_told_apart`. Answers RN-243 with `blocking_told_apart`.
- **Rejected**: past audit entries rewritten at once (516 T27's plan section, which gives no reason).
- **Reopens**: a cut proposed on minutes that no report had said the work waits on.

## Where the kinds of minutes belong (2026-12-25, 528 T62)

- **Weighed**: this decision, `BUILDER_STEP_WEIGHED` and `TIME_THE_GOAL_COUNT_THE_GATE`.
- **Taken**: this one. 528 T62's plan section (D3) records the rule placed here and `waits_apart` left as it is, and gives no reason for
  the home; the reasons in this entry are its writer's own, and no other source records them.
- **Rejected**: `BUILDER_STEP_WEIGHED`: its `waits_apart` applies this to the list of builder steps alone.
- **Rejected**: `TIME_THE_GOAL_COUNT_THE_GATE`: it says what a speed change aims at and what may refuse, not what a figure must say.
- **Reopens**: a rule on what a time figure must say that has nothing to do with where the time went.

## A build over several calls, and its slot wait (2026-12-25, S135)

- **Weighed**: a build tied only to one call that holds it whole, as before, against one cut over its check's calls as its slot wait was.
- **Taken**: `compile_by_crate` cuts it over the calls, and its listed seconds leave the wait out: builds that
  outlasted their call were 717.6 of the 895.7 build minutes of builders' checks from 06:00Z to 12:00Z of 2026-12-25, and were booked nowhere.
- **Rejected**: the time between two calls booked as compile too: the builder's own turn holds it already.
- **Reopens**: a check that no longer runs on past its call.

## Each crate compiled named, with cargo's reason (2026-12-25, S1590)

- **Weighed**: cargo's log of its fingerprints, asked by a variable on the checks' own calls, against cargo's timings report and a wrapper
  around the compiler.
- **Taken**: `units_named`, from cargo's log and the times of the files it writes for each unit: it starts no process, and cargo counts
  neither the variable nor its value as a change.
- **Rejected**: the timings report: a page for a reader, with no reason beside a crate.
- **Rejected**: a wrapper around the compiler: it knows the crate and the time, never why cargo asked for it.
- **Reopens**: a compiler release after which the lines carry units with no `why` (the one test that runs the real cargo fails).

## A tool build's line says it too (2026-12-25, S1750)

- **Weighed**: cargo's log handed to the line's writer in a file of its own, against its lines put after cargo's messages in the file
  handed over already.
- **Taken**: `units_named` holds for the tool builds, by the one reader of the checks, and the log goes in the file handed over already: a
  gate program built before the change passes its lines by.
- **Rejected**: a file of its own: a new word on the call, which an older gate program refuses whole, so the call would be made again without it.
- **Reopens**: a tool build's line with `rebuilt` and no `units` after a compiler release.

## Research says which task waits on it (2026-12-25, S1720)

- **Weighed**: a refusal at the start, against a default written into each brief, and against reading the wait from the tasks alone.
- **Taken**: `research_waiter_named`. S1602 found 0.0 blocking minutes booked to research on two days, by default and
  not seen.
- **Rejected**: `none` written where a brief is silent: it is the same false zero, now with a line to vouch for it.
- **Rejected**: the wait read from the tasks for every start: it is what the lane's own starts do, but a session that starts research by
  hand may wait on it with no task saying so.
- **Reopens**: at the look of 2027-01-08, a week of page-session lines of which more than one in ten has no `blocks`, or all say `none` while a task
  that names the research as its wait stood open.

## A total, or its parts (2026-08-15, the migration plan; joined here 2026-12-26, 503 T80)

- **Weighed**: the total alone, which is cheaper, against its phases, against its functions.
- **Taken**: `parts_with_total`. The migration plan gave it to the GM on that date; `F503/rulings-2026-08-15.md` says what is on record.
- **Rejected**: the total alone: the wrong part gets tuned.
- **Reopens**: a phase too coarse to say what to do.

## A crate's line says whether the shared cache served it (2026-12-26, S2005)

- **Weighed**: which of a run's crates the shared compiler cache served, where its counts say only how many: S1506's run 1020049 had 29
  hits and no miss and read as 33 crates and 181 s compiled. The cache's own log, against the order of what a compile prints, against a
  mark the cache's compiler takes away as it runs.
- **Taken**: `units_named` says `served`, by the mark. A cache that has the crate never runs the compiler to compile. The key of a crate does
  not change with the compiler's name (one crate asked by five names, one key; tried 2026-12-26), so what stands in the cache stays good:
  46 of 55 units were served to an empty target directory, and the other 9 were the changed crates, those built on them and the test.
- **Rejected**: the cache's log. With `SCCACHE_LOG` set, to `off` even, its server compiles in place of the wrapper, and the compile is no
  longer cargo's own descendant (12 compiles asked of the server against none, on two crates).
- **Rejected**: the order of a compile's messages, which differs between the two and which nothing promises.
- **Reopens**: a new version of the cache; or a `shared-build` line whose `hits` differ from the served crates of its run's `build` lines.

## A compiler token's wait is a wait under any slot directory (2026-12-26, S1259)

- **Weighed**: which `slot-wait` lines a measurement's own scratch slot directory marks `scratch`, and so keeps out of the waits: every one,
  as since 451 T426, or those for its slots alone. Since 497 T54 the tokens are the machine's under any directory.
- **Taken**: the slots' alone, for `compile_by_crate`: a wait for a token is a real wait on the machine and is taken off the compile. No
  line had been booked wrong yet: none of the event logs written to since 2026-12-24 holds a marked one (read 2026-12-26).
- **Rejected**: the readers telling the two apart by the token line's `ticket`: each of them would have to, where one writer knows.
- **Reopens**: a `slot-wait` line that holds both `ticket` and `scratch`.

## A close-out's working minutes read from the transcripts (2026-12-26, S1452)

- **Weighed**: a further attempt after 133 T32 and 516 T27, not enough because the one asks that a time be computed and the other that a
  `measure` report say its kind: a close-out's trial line gave a time truly computed, the clock from the brief to now, under the name of
  working minutes (524 T56 read 536), and a script's prompt wrote it, which is no such report.
- **Taken**: `clock_read` and `blocking_told_apart` as they read. `make spent TASK=` computes the working minutes, and the close-out's
  figures give them and the elapsed ones each by its name. A silence over 10 minutes is a wait (GUESS: the longest a foreground command runs).
- **Rejected**: the word "elapsed" alone: the trials' minutes are read beside a decision's size, and hours in which nobody worked say
  nothing of that.
- **Reopens**: a trial line whose working minutes are its elapsed ones though its run stood waiting.

## The list for task handling tells the kinds apart (2026-12-27, 530 T16)

- **Weighed**: a further attempt after 516 T08, 516 T27 and S1452, not enough because a question was missing: they hold a builder's steps,
  the reports and a close-out's figures to it. The lists for a check and a speed-up ask whether the work waits, and question 3 of the one
  for task handling asked a step's minutes alone (RN-243).
- **Taken**: the words in that question; `blocking_told_apart` stands as it was.
- **Rejected**: a question of its own: it is the same look at the same figure.
- **Reopens**: a step of task handling cut or kept on minutes that nobody had said the work waits on.

## The list for task handling points to the question for a speed-up (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T16, not enough because a question was missing: it wrote out in question 3 of the list for task handling the words
  and the case that question 2 of the list for a speed-up already held.
- **Taken**: question 3 still asks whether the work waits, and points to the other for how the kinds are told apart. `blocking_told_apart`
  stands as it was. The pointer to RN-243 stands at the speed-up list alone.
- **Rejected**: the words taken out whole: a task on task handling alone is never asked the other list.
- **Reopens**: an answer to question 3 that gives minutes and does not say whether the work waits on them.

## A suspend is told in the line it falls in (2026-12-27, S2204)

- **Weighed**: a first attempt. A test build's line said 2,797 s and nothing compiled; the sampler, which writes every 10 s, has no line from
  19:40:29Z to 20:27:13Z that day, and no other tool wrote one: the machine was suspended. So: a limit on a build with no output, a record
  of suspends by the sampler, or the seconds written in the step's own line.
- **Rejected**: the limit: nothing hung, and the build had worked for a few seconds.
- **Rejected**: the sampler's record: each reader would have to join it to the lines, and the sampler can be off.
- **Taken**: `suspend_told`. The readers' minutes still count the suspend, which S2241 is to mend.
- **Reopens**: a step's line over 5 minutes across a gap in the sampler's record, with no `asleep`.

## A finished task's blocking is told apart by the tool (2026-12-28, S2285)

- **Weighed**: a further attempt after 516 T27, not enough because nothing did it: that rule had each report say which of its figures the work
  waits on, and left it to a session to work out what held one task up. The GM, 2026-12-28: "does this breakdown actually distinguish overlapping and
  non-blocking stuff from blocking stuff? ... at the tooling level, so that that's not something that you have to remember?" So: a short
  table cut from `make task-time`'s page; the same worked out again from transcripts when asked; or the rows logged as a task finishes.
- **Taken**: `blocking_told_apart` has a finished task's rows logged with its other figures (`held`), and `make task-time-turns-and-tokens` print
  them: for the median task first, for one by `T=`. Tasks are ranked there by the minutes that held them up, idle time left out.
- **Rejected**: `make task-time`'s page: it takes minutes to make and books a check by its make target, not its steps. The transcripts read
  again: that report reads the log alone (`TASK_USAGE_LOGGED.reported_from_log_alone`), and transcripts are deleted.
- **Rejected**: the older lines written again, as in S2209: a task logged before this says so in its table.
- **Reopens**: a task's table whose largest row does not say what was waited for: two make targets in one row, or no step recorded.

## A check's time around make has its steps (2026-12-28, S2293)

- **Weighed**: a further attempt after S2285, not enough because it had a check's time told by its steps and `last-run.sh`, which holds a builder's
  check, wrote none. So: steps of its own; or its time left under `no step recorded`.
- **Taken**: `parts_with_total`: a run's `run-start`, from the call to make, and `run-keep`, from make's end to the answer. Of the 14 calls from
  04:00Z to 06:21Z on 2026-12-28 that began with `make builder-checks` and had a step, each had 2 to 15 s before the first.
- **Rejected**: the lines written by the call: each builder would wait for a launcher's start. The run's own process writes them once it has
  answered.
- **Rejected**: steps for what `l7r-rust` does at its two ends: S2286 names those, in the same files.
- **Reopens**: a finished task's table whose largest row is a check's `no step recorded`, once S2286 has landed.
