## 2026-12-26: a program is the task's own where a crate below it is (S2038)

- **Weighed**: a further attempt after S1992, not enough because of a plain bug: it knew a rebuilt program by its own crate alone. S90 changed the
  `archive` crate, and the programs over it, due each time, counted 7. Counted again (measured 2026-12-26, `make pace SINCE= UNTIL=`, old build and
  new): from 16:38Z to 20:39Z 0.2 a task to 0.0, with 4 of 97 tasks past the limit to none; from 12:38Z to 16:38Z 0.1, with S1961
  (3 builds, all marked by the launcher) and S1933 (2) past it.
- **Taken**: `finished_tasks_looked_at` asks of a rebuilt program whether it stands on a crate of the task's, at any depth, and reads the file its
  build line gives as the reason. A build that the launcher marked `(tool unchanged)`, no reason given, is counted all the same: a changed shared
  library alone is no cause to build a tool (`TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built`).
- **Rejected**: the reason alone. It names one newer file and says "a listed source is gone" or "no record of a green build" where it names none.
- **Rejected**: a program over a changed crate still counted where the base had moved. The task had changed the
  tool's own code, which no kept build holds.
- **Reopens**: a look whose reader finds a program named there that held the task's change.

## 2026-12-26: a crate held against its own usual time (S2036)

- **Weighed**: how the look tells slow compiling from a large crate. Seconds a crate named a task that tested one large crate once: at the look of
  20:39Z 9 of 83 tasks were past 26 s, and 4 of those took under twice what the crate always takes (measured 2026-12-26, `make pace SINCE= UNTIL=`).
- **Taken**: `finished_tasks_looked_at` sets each compiled crate against the median of others' builds of the same crate, kind and profile in the last
  day, and a task's figure is its seconds over those. The limit stays at twice the usual. Over the same hours 15 of 83 tasks are past it, 1.6 a task.
- **Rejected**: the limit raised, or a task with few crates left out: both would hide the slow ones among them.
- **Rejected**: a table of usual times kept in the settings. It would need an edit whenever a crate grew. The price is what the entries of
  2026-08-30 and S1927 turned down in a limit: a usual that follows recent runs rises with a slowdown spread over days, though the limit of 2
  does not. That one is left to `compile-min-a-change`, promotion's builds of the same crates on the same machine, whose limit is in minutes.
- **Reopens**: a look whose reader finds a task named there for the size of its crates, or a day of slow builds that no figure of the look named.

## 2026-12-26: a crate whose tests grew slow is named by the look (S968)

- **Weighed**: a further attempt after feature 171, not enough because other: it judges whole make targets against pinned numbers, and no crate's tests
  had one. Where a crate's test time is held against its own past. The reviews crate took 487 s a run for 9 s before, for four days, with nobody
  told. The logs of promotion's runs hold each crate's time, and the slowest tests of a program past 30 s, so nothing need be run or timed.
- **Taken**: `finished_tasks_looked_at` counts the crates whose tests take over twice their median of the week before and 60 s or more. Answers RN-193
  with `finished_tasks_looked_at` for the crates; the hook suites are the task's below.
- **Taken**: the fastest run of the look's hours, over the look's load. Replayed over the 132 looks from 2026-12-02 to 2026-12-26 (measured 2026-12-26,
  24,127 crate times in promotion's kept logs), it names reviews at 15 looks from the day it began and other crates at 3.
- **Rejected**: the median run with no load taken out. It names reviews one look sooner and other crates at 30 looks, most of them hours of a busy machine.
- **Rejected**: a pinned number a crate, as `baseline_pinned` has for a target: some 94 numbers, each edited whenever tests are added. The price is what
  2026-08-30 and S1927 turned down in a limit: a median that follows recent runs rises with small steps, so a crate that slows by under double a week
  is never named, and one left slow for days becomes its own usual. What this looks for is the jump.
- **Rejected**: a red, or a line in the promotion itself. A time is no fault of the change that meets it, and a line in a log is read by nobody.
- **Rejected**: the hook suites' own times counted here too. The gate keeps the last time of each alone, so there is no week to hold it against: a task of its own.
- **Reopens**: a crate found slow by hand that no look named, or three looks in a row whose reader answers `CHANCE` to this figure.

## 2026-12-26: the ceiling of `make quick` fixed at any baseline (S1436)

- **Weighed**: a further attempt after feature 171, not enough because a plain bug: its spec fixes `make quick` at 15 s (FR-001), and the table made
  that wait on a baseline of 11 s or less, as `make done`'s 45 s waits on 35 s. A baseline moved to 12 s gave 16 s. 526 T51 found it and filed it.
- **Taken**: `ceiling_derived` and `quick_on_the_run` as they stand. The row of `make quick` names no baseline for its ceiling to wait for, and the
  code reads such a ceiling as always in force. A test tries baselines of 5, 11, 12 and 40 s.
- **Rejected**: the derived ceiling capped at the stated one for every row. `make done`, at a baseline of 400 s, would be held to 45 s and fail every run.
- **Reopens**: the GM rules that a `make quick` over 15 s is to pass once its baseline is moved up for checks he wants.

## 2026-12-26: `make quick` judged again, and what a full `make done` is (S1435)

- **Weighed**: a further attempt after 171, 174, 192, 440, 526 T51, not enough because nothing enforced the rule. `make quick`'s call had gone with its
  Python tests (449 T78), `make done` marked every run incremental (449 T70), and nothing was red; 526 T51 found both and filed them. Which runs each check can fairly judge now.
- **Taken**: `quick_on_the_run` for a run that built no tool, its baseline pinned at 9 s: five such runs took 3.7 to 17.7 s net of load, median
  8.5 (`measurements/results/2026-12-26T23-55-00Z/`). The ceiling is still the GM's 15 s. The green is recorded after the verdict.
- **Taken**: `full_runs_only`, a full run being one with `FULL=1`. The 400 s of `make done` stands, armed. A test reads both recipes, so a call
  lost in a rewrite is red.
- **Rejected**: `make done` judged on the runs that reuse results. Their time follows how much changed, and a fuller promotion would look slower, which
  the GM will not have (S1957).
- **Rejected**: the row of `make done` not armed, on the ground that its 400 s was the Python gate's. The GM named that number (192), and 174 judged a
  loose bar better than none. The fifth full run may be refused by it with nothing slower; a new number is measured first, then goes to him (S2078).
- **Taken**: `quick_net_of_load` stops at a slowdown of 2.24. 440's `Reopens` came true: seven runs of one unchanged `make quick` came to 3.7, 6, 8.5, 9,
  12, 17.7 and 36 s net, at slowdowns of 2.43 to 11, and the bound stands under the least of them. 440 had two runs put right at 2.74 and 3.00, so it is cautious.
- **Rejected**: every run over 15 s net refused. Two of those seven would have been, with nothing slower in them.
- **Reopens**: two `make quick` runs refused whose next run passes with nothing changed, or a day of `make quick` runs all left unjudged for the load.
- **Measurements**:
  - `measurements/results/2026-12-26T23-55-00Z/`: `make quick` with no tool built, five runs timed beside the calculation loop at loads of 35 to 48: 3.7 to 17.7 s net
    of load, median 8.5, so the baseline is 9 s. Two more, timed by the recipe: 12 and 36 s.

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
