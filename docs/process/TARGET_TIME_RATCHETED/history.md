## 2026-12-26: the idents' check asks its patterns of less text (S2077)

- **Weighed**: a further attempt after 440, S1435, not enough because other: both corrected the time that is judged and left the work as it was. How
  `make quick` stays further under its ceiling on a loaded host. The check of the process idents was its dearest step, 29 to 33 processor seconds
  in three runs at a load near 70, since each part cut or matched all the text it read. The next dearest, `gm-attributions`, is S2112.
- **Taken**: `quick_on_the_run` as it stands. Each part looks for the fixed mark of what it wants, a `_`, a `/` or the word `const`, and asks its pattern
  there alone. Old and new run in one process over the same files gave the same answers; the five parts changed took 7.5, 3.6, 6.0 and 12.0 processor
  seconds where they took 14.8, 6.6, 10.0 and 21.8 (measured 2026-12-26, four runs, the thread's own time, load near 48 in the last three).
  Timed whole, old and new by turns, no difference showed: the old code alone took 8 to 25 processor seconds as the load moved.
- **Rejected**: the task files read side by side. In four paired runs it was sooner in two and later in two, so it was taken out.
- **Rejected**: what the check read kept between runs. It would need every file it depends on named, for a check that reads the whole tree.
- **Reopens**: the least of five runs of the check over the whole tree at 8 processor seconds or more, where the least of seven was 8.2 before.

## 2026-12-26: the GM attributions' check asks its patterns of less text (S2112)

- **Weighed**: a further attempt after 440, S1435, S2077, not enough because other: the first two corrected the time that is judged and left the work
  as it was, and S2077 took work out of another check, naming this one as the next dearest.
- **Taken**: `quick_on_the_run` as it stands. `check gm-attributions` asks its pattern of a CANON claim only of a line that holds the word (6 of the
  275 Rust files read hold it), its pattern of a ruling only of text that holds "GM", and counts the lines above a page's comment only for one it
  refuses, where it counted them for each of 13,711. Old and new run in one process over the same files gave the same answers: none refused in the
  tree, and the same 130 where no record could be found. The new took 0.18 to 0.32 processor seconds where the old took 0.74 to 3.76 (measured
  2026-12-26, six pairs, the thread's own time, load 55 to 75).
- **Rejected**: the pages read side by side. It moves the work to other threads of a loaded host, and S2077 found no gain in it.
- **Reopens**: the least of five runs of the check over the whole tree at 0.6 processor seconds or more, where the least of five was 0.9 before.

## 2026-12-27: the 400 s of `make done` put to the GM, unmoved (S2078)

- **Weighed**: a further attempt after 174, 192, S1435, not enough because each number was of the gate as it then was, and nothing asks for a new
  one when the gate is replaced. A new number measured, the row no longer armed, or the 400 s left as it stands.
- **Weighed**: whether `make done` still gates anything. It does, what goes to main, but it has not run since 2026-12-22, the day the GM switched
  validation off (the lane's `hold.json`). Validation runs it without `FULL=1`, so the ratchet would judge none of its runs either.
- **Taken**: a duty added to `baseline_pinned`: whoever replaces what a judged target runs measures its baseline again. The line stands at both
  recipes in `scripts/make/gate.mk`. It is the session's addition, not the GM's words.
- **Taken**: the 400 s as it stands, since the number is the GM's. The question is on his list (Q4, `make gm-review`), with the row not armed
  recommended and the 400 s kept in it, because `PUSH_NEEDS_GREEN_GATE.too_fast_refused` takes its floor for a full run from it.
- **Rejected**: a number taken from the runs on record. The last 25 full ones are the Python gate's, and the Rust gate's 296 green runs of December
  reused results: 10 to 2,540 s, median 220, which times the change (`full_runs_only`).
- **Rejected**: five full runs made now. They would build the whole gate five times beside the builders, for a check that nothing calls.
- **Rejected**: a check that refuses a changed recipe with an unmoved baseline. Most edits of a recipe leave its time as it was, so it would stop
  correct work.
- **Reopens**: the GM's answer, five green `FULL=1` runs on record, or a judged target rewritten with its baseline neither measured nor filed.
- **Measurements**:
  - `measurements/results/2026-12-27T01-30-00Z/`: the 1,239 runs of `make done` since 2026-11-10T05:26Z: 665 green, all reusing results, 481 failed,
    93 already verified, none with `FULL=1`.

## 2026-12-27: the 400 s of `make done` stays armed, and Q4 is cut (S2105)

- **Weighed**: a further attempt after 171, 174, S1435, S2078, not enough because the first three turned the unarmed row down without
  saying that the GM had, which stood in 171's `spec.md` alone, and S2078 put the choice to him again. The row armed, or not
  armed until the Rust gate has full runs.
- **Taken**: the row as it stands, `baseline_pinned` unmoved at 400 s and armed. He was offered `make done` left unarmed on 2026-08-30 and
  declined (171's `spec.md`, D1), so escalation-check cut Q4 on 2026-12-27. Nothing waited on his answer: no green `FULL=1` run is on record.
- **Rejected**: the row not armed, which S2078 recommended: it is what he declined. That the fifth full run may be refused with nothing
  slower is met by measuring first, as below.
- **Reopens**: green `FULL=1` runs on record. Their median is pinned with its reason before the fifth is judged, or from those five if the
  fifth is refused with nothing slower. A number materially off 400 s goes to the GM as a `know` question.

## 2026-12-27: a library is held with the texts below it (S2120)

- **Weighed**: a further attempt after S1992, S2005 and S2038, not enough because of a plain bug: each mended another miscount, and a library
  still counted as compiled before by its own text alone. Of 82 tasks about 2,600 s of due compiling was marked needless. Counted again
  over 2026-12-26T23:01Z to 12-27T15:29Z, 112 tasks: `compiled-before-s` 35.8 s a task to 3.9, `moved-s` 47.2 to 3.9, 23 tasks past it to 4.
- **Taken**: `finished_tasks_looked_at` asks whether a crate was compiled before over the same texts, at any depth, as its tree last had them; its
  tests are asked for what they alone stand on too. `moved-s` counts those alone, whatever their settings, and `compiled-before-s` those of the same settings.
- **Taken**: what is left out is told in every look as `others-new-text-s`, 43.2 s a task in those hours. The GM's words on needless
  recompiling were said of the old `moved-s` (204.1 s, then 65.1), so the fall is a recount and no speed-up: those two looks now give 40.0 and 4.4.
- **Rejected**: a limit for `others-new-text-s`. Somebody has to compile a new text once, and a limit would file tasks over nothing again.
- **Rejected**: a lower crate that a tree made none of that day taken as different: it stood there unchanged, and needless compiling would be missed.
- **Reopens**: a look whose reader finds a library named there that stood on a new text, or `others-new-text-s` at 120 s a task or more (a GUESS).

## 2026-12-27: closing turns make no second task (S2196)

- **Weighed**: a further attempt after S1992, not enough because of a plain bug: it joined a task's rows within one look, and a builder's closing
  turns, logged after a look had counted the task, stood in the next look as a task of their own. In eight looks 23 of 418 tasks were such
  (measured 2026-12-27, `make pace SINCE= UNTIL=`, old build and new). In the look of 22:19Z the 21 tasks become 16, `turns` goes from
  55.0 to 71.4 and `paper-turns` from 11.1 to 14.5: a recount, and no task grew.
- **Taken**: `finished_tasks_looked_at` counts a task in the look that holds its whole row, and in no other for its closing turns.
- **Rejected**: those turns added to the look before. It is written and answered by then, and 21 of the 23 had 2 or 3 turns.
- **Rejected**: a limit moved for the higher means. A limit is held to each task alone.
- **Rejected**: the kept looks counted again. The price: they read up to 23% low in `turns`, one of 3 tasks 56%, so a speed-up of `turns` or
  `paper-turns` judged across this landing (S1939) looks a little worse than it was.
- **Reopens**: a look whose reader finds a task there that an earlier look counted, or closing turns left out that come to 5% of the turns in
  a look of ten tasks or more (a GUESS).

## 2026-12-28: where a builder's minutes go beside its compiles (S2209)

- **Weighed**: a further attempt after 385 T77, 494 T87, 516 T08 and S1927, not enough because other: each wrote minutes down or told a part of
  them, and none set a task's minutes against what its change needs. A small change took 14.7 minutes at the median, most of them past no figure. Counted over the logs (measured 2026-12-28), 265 tasks of 2026-12-26T17:07Z to 12-27T03:00Z and
  54 of 12-27T17:00Z to 12-28T01:50Z: minutes at work, the median by code lines changed, 14.7 then 9.8 (1 to 10), 19.4 then 5.0 (11 to 40),
  24.7 then 11.4 (41 to 150), 47.6 then 32.5 (more). The second hours hold 5, 3, 13 and 13 such tasks: too few to call a fall.
- **Taken**: `finished_tasks_looked_at` holds a task's minutes at work by the size of its change, the minutes of its `make builder-checks` that
  neither compile, test nor wait, its runs of it, its refused hand-ins, its minutes of plan review and those between two builders.
- **Taken**: what the minutes went to told by part, with no limit: of a change of 1 to 10 lines tests took 4.8, make targets not booked 2.4, plan
  review 2.4, the model's turns 2.3, compiling 2.3, the wait for a slot 1.3, files and git 1.0, and what no part names 0.1.
- **Taken**: the reader of a look also asks whether each figure still measures the right thing, and whether minutes went where none counts.
- **Rejected**: one figure of minutes with a limit that grows by the line. Its mean would move with the sizes of the hours' tasks.
- **Rejected**: limits near the medians. They come from the aim of a 4-line change in about 3 minutes, so many tasks stand past them at first.
- **Rejected**: the first scripts kept beside it. They named one session's files and one night.
- **Reopens**: a look whose reader finds a figure that falls while the minutes at work do not, or answers three times running that these limits
  only repeat what an open task holds (a GUESS).

## 2026-12-28: what a small change's builds compiled, by why (S2227)

- **Weighed**: a further attempt after S1927, S2120, S2209, S1516, S1811 and S2213, not enough because other: the first three tell the compiling
  that was not needed, and all of it in minutes, and not what the rest is; the others split it, each by a script of its own that runs only by hand.
- **Taken**: `finished_tasks_looked_at` tells, for a change of 1 to 10 code lines, the seconds of six parts, each compiled crate in one. Over
  2026-12-26T22:00Z to 12-28T01:45Z (`make pace SINCE= UNTIL=`, 13 such tasks that built), seconds a task: its own crates' tests 42.6, crates the
  base moved 39.9, crates above its own 30.9, libraries nothing used 11.1, its own crates 1.8, crates not ours 0.0.
- **Taken**: S2213's two scripts out of the tree. S1516's and S1811's stay: their records rest on a split of every task's day.
- **Rejected**: a limit for a part. A change needs some of most of them, and `moved-s` holds what none needs.
- **Reopens**: a look whose reader finds a crate in the wrong part, or a week in which no answer or task names one of the six (a GUESS).

## 2026-12-28: the look walks one task's every step (S2296)

- **Weighed**: a further attempt after S2209, not enough because a question was missing: it told where the minutes go and not what each step should take. S2202 took one step it had chosen, and S2225 the next, while `check process-idents` stood three times a task. S2227 walked by hand
  from the first step to the last had 10 of 17 steps at ten times what they should take or more, or above (measured 2026-12-28, S2227's log and processor
  seconds by `/usr/bin/time`).
- **Taken**: `steps_walked`. The program chooses the task and walks it, and the reader the look has already answers. A step held by an open task
  is not asked of again.
- **Taken**: the clock stands in where a log line holds no processor seconds, and the page says so. Most lines hold none yet (S2292, S2286).
- **Taken**: a row with no `should` is asked of too, unless its `task` is open, and `steps-no-should` counts such rows on the look's line. S2311 holds the 51
  that stood; were they passed over, the figure of steps far above would read 0 with nearly nothing judged.
- **Rejected**: every finished task walked. The median shows what a task meets, and one page stays short enough to be answered.
- **Rejected**: a session told to walk one by hand. It was remembered once.
- **Reopens**: a step found far above need, by the GM or a session, that stood in the walked tasks and was asked of nobody.

## 2026-12-28: a task whose work is in its tests is sized by them too (S2329)

- **Weighed**: a further attempt after S2209, not enough because of a plain bug: it left every test line out of a change's size. S2308 rewrote a slow
  memory test and was held as 5 code lines to the 6 minutes of the smallest change, at 55.8. How a task of tests is told from a fix with its tests.
- **Taken**: `finished_tasks_looked_at` adds a task's test lines to its size where it took out more of them than it changed code lines, or changed
  no code. The look's row and page give both counts. Tried on the 519 tasks with a commit in the looks since 2026-12-26 (measured
  2026-12-28, `git log --numstat` of each one's newest commit): 43 are sized by both and 34 change size, 7 of them out of the 35 of 1 to 10
  lines, and 19 with no code get a size.
- **Rejected**: both counted wherever test lines outnumber code lines, as the task first put it. That holds for 203 of the 519 and for 29 of the 35
  smallest, since nearly every fix adds more tests than code: the figure of small changes would have lost nearly all of them.
- **Rejected**: a figure of its own for tasks of tests. It would need a limit nobody can derive yet, and few tasks a look would have it.
- **Reopens**: a look whose reader finds a task held to the wrong size for its test lines, tests only added beside a little code among them.

## 2026-12-28: a run's time that no step names has its own name (S2326)

- **Weighed**: a further attempt after S2209, not enough because of a plain bug: `measure_usage` booked all of a check's run that was not compiling,
  testing or waiting as tests, so `tests-min` told mostly of other things, and `checks-other-min` left out the gaps between a run's steps.
- **Taken**: `finished_tasks_looked_at` tells `checks-min`, the named steps of the checks, and `no-step-min`, what no step names, apart from `tests-min`.
  A run is known by its lines in the event log, so a check that a script started is told as one. Written again from their transcripts, 111
  rows of 03:45Z to 08:30Z have 1.1 min of tests a task, 2.7 of named steps and 4.7 of no step; S2289 has 1.1, 10.7 and 14.1 where it had 25.8 of tests
  (measured 2026-12-28, `make usage-fill` on a copy of the log). Each row still adds up to its wall time.
- **Taken**: `checks-other-min` goes from a run's first step to its last, 3.3 a task where it was 2.5 (measured 2026-12-28, `make pace` over 03:45Z to
  07:30Z, 90 tasks). Its limit stays: what a check should take did not change.
- **Taken**: the step `check`, the compile of the crates above a change, is told as compiling. It was named a check's own step: 20 min in 30 lines
  (measured 2026-12-28, the event log's last 1,694 runs). The rows above were written before this, the 3.3 after it.
- **Rejected**: the older rows of the usage log written again. A look over hours before this landing has the old lump in `tests-min`.
- **Reopens**: a look whose reader finds in `tests-min` time that ran no test, or `no-step-min` the largest part of three looks running (a GUESS).

## 2026-12-28: what is no step is not walked (S2366)

- **Weighed**: a further attempt after S2296 and S2341, not enough because of a plain bug: the walk's own comment called the compiler cache's server no step, and
  the walk asked of it all the same, and of a check whose seconds the hand-in's step that ran it holds already. S2341 left out one kind of line
  and not these. Both left out by name, against a mark in the log's lines.
- **Taken**: `steps_walked` leaves out the cache's server and the checks a hand-in runs inside its own step, from the steps and from the time held. All 154 such
  checks in the event log ran inside `write:lists` (measured 2026-12-28); one that ran in no other step would show as time no step names.
- **Rejected**: a mark in each line of the log: the lines written so far would still be asked of.
- **Reopens**: another line of the log that is no step, asked of at a look.

## 2026-12-28: only the runner's look is kept, and it reads develop's settings (S2408)

- **Weighed**: a first attempt. `make pace` kept a row, a page and a reader for whoever typed it, by the limits and the steps' list of that caller's tree.
  Of the 8 looks kept from 2026-12-27T22:19Z to 2026-12-28T12:24Z, 4 have no `pace-looked` line of the runner's (measured 2026-12-28,
  `l7r-lane/pace.jsonl` beside `lane.jsonl`). The last was a builder's in a light tree whose list lacked most of develop's `should`s.
- **Taken**: `finished_tasks_looked_at` keeps a look only for `make pace KEEP=1`, the runner's own command, and that one reads both files as `develop` holds
  them. Any other call prints the page of the same hours and keeps nothing, by its own tree's files, so that a limit may be tried before it lands.
- **Rejected**: a refusal of the bare command. A builder may want the figures, and printing them harms nothing.
- **Rejected**: the runner known by its process or by its `pace-looked` line. That line is written after the look has started, and the word is plain to read.
- **Rejected**: the four rows taken out of the log. Their figures are true of their hours, and the looks after them begin where they end.
- **Reopens**: a kept look with no `pace-looked` line near it.

## 2026-12-28: a measurement's scripts are no code (S2418)

- **Weighed**: a further attempt after S2209 and S2329, not enough because of a plain bug: S2209 took the list of code kinds from the first scripts, Python
  in it, against its own words, and looked at no file's place; S2329 mended the size for test lines alone. S2261 measured and changed no code, and was
  held as 57 lines to 16 minutes, at 24.1.
- **Taken**: `finished_tasks_looked_at` leaves out of a task's size the files under a `measurements/` directory, by where a moved file stands now, and
  Python with them, of which none is tracked elsewhere. Over the 612 tasks of the looks so far 69 change size, 39 of them their class, 24 to no size
  (measured 2026-12-28, `git show --numstat` of each one's newest commit).
- **Rejected**: Python named in the words instead. No Python is written here but in such scripts.
- **Rejected**: the kept rows written again. Each says what its look judged by.
- **Reopens**: a look whose reader finds a task sized by files that are no change of code, saved scripts in a directory of another name among them.
