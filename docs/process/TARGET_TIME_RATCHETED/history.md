## 2026-12-26: the finished tasks looked at every four hours (S1927)

- **Weighed**: how a slowdown of the builders is seen within hours, after compiling went in one night from 2.3 to 8.4 minutes a small change and
  only a report asked for beforehand showed it: one standard change timed over and over, or the work already done held against its need.
- **Taken**: `finished_tasks_looked_at`, the GM's design of 8:15 AM: a program every four hours, limits thought reasonable, a checklist for what needs
  judging. `turns_counted_in_two`, his words of 8:32 and 8:36 AM: right wakes and needless ones apart, both together at 2 an hour.
- **Rejected**: the standard change. It was built in part when the GM turned it down: "really heavy", and "we might overfit to that same 4-line change".
- **Rejected**: a limit set from recent runs, for the reason of 2026-08-30, and a revert made by the program, which would be the one change on `develop`
  that no test had seen.
- **Reopens**: thirty days of looks in which no figure fell after a task that a look had named landed (a GUESS).

## 2026-12-26: a speed-up held to the figure it was to lower (S1939)

- **Weighed**: how a speed-up that sped nothing up is seen, where no look had named its task. S1927's title, part 6, asked for it: the
  session's list under the GM's words of that day, that things get better on their own.
- **Taken**: `finished_tasks_looked_at` asks a Speed-up for `FIGURE=` at its filing, and a look judges it once: six looks after it closed against the twelve
  up to its landing, fallen where under nine tenths (each a GUESS). One whose
  figure is gone, or that a week of looks went by without, is named as one that no look can judge.
- **Rejected**: judging it at every look, which would name one task every four hours for good.
- **Rejected**: the closed task's file opened again. A new task that names it keeps what landed as it landed.
- **Reopens**: of the first ten tasks named, eight answered as chance (a GUESS).

## 2026-12-26: promotion judged by the changes it carries (S1957)

- **Weighed**: by what the four-hourly look should judge promotion: the length of a run, its minutes in all, or what each change it carried cost and waited.
- **Taken**: `finished_tasks_looked_at` takes in two figures, compile minutes a change with Rust in it and the mean wait from `staging` to `develop`,
  with the finished tasks landed an hour beside them. In the 48 hours to 2026-12-26T14:30Z they stood at 3.1 minutes and, by four-hour looks, 7 to 60.
- **Rejected**: the length of a run and the minutes in all: both rise when builders do more, and the GM wants no one led to "make builders less
  efficient to "improve" promotion performance".
- **Reopens**: thirty days of looks in which neither figure fell after a task that a look had named landed (a GUESS).

## 2026-12-26: the look reads the end of each log (S1961)

- **Weighed**: how the look of every four hours costs less. Over the four hours to 15:18Z it took 11.9 processor seconds and 211 MB where it needs
  about 1 and 30 (measured 2026-12-26, `/usr/bin/time` on the look's program): it read 914 MB of logs for the 119 that could matter, kept fields no
  figure reads, and had git compare the files of every commit of two days for those of some seventy tasks.
- **Taken**: each log read from where its lines are as old as the window, only the needed fields kept, and git asked for the tasks' own commits. 4.7
  seconds and 60 MB, with the same figures (four runs each, by turns); 156 MB of the logs is read.
- **Rejected**: the look's program built with optimization. It would lower the 2.9 seconds that are the program's own, but every tree that builds the
  measurements' program would pay the longer compile, for 17 processor seconds a day at most.
- **Rejected**: S1939's reading of every closed task's header made narrower, 2.1 seconds a look or 13 a day: asked of the lately closed alone, a task
  that a look had missed would never be judged.
- **Reopens**: a look that takes 10 processor seconds again (`time make pace SINCE= UNTIL=` over the last four hours), or a look that lacks its build
  lines while the logs hold them.

## 2026-12-26: the look counts runs and the builders' own turns (S1992)

- **Weighed**: whether five figures of the first kept look stood past their limits by the work or by the counting. Counted again over the same four
  hours and 68 tasks (measured 2026-12-26, `make pace SINCE=2026-12-26T12:38:00Z UNTIL=2026-12-26T16:38:00Z`, old build and new): red-runs 9.6 a task to
  2.2, builds-without-an-edit 5.4 to 0.3, same-text-again 20.3 to 2.2, tools-not-its-own 0.7 to 0.3, moved-s 204 to 114, paper-turns 12.2 to 11.2.
- **Taken**: `finished_tasks_looked_at` counts a run once however many crates it built, a repeat only where nothing below the crate is new since its last
  compile, a task's commit by the file it closed, and the builders' turns alone, which each part of a usage row now tells.
- **Rejected**: every turn of a reviewer taken off `paper-turns`. Most of them were never in it, and 22 tasks are past its limit without them: S2002.
- **Rejected**: a limit moved. The figures were wrong and not the limits.
- **Reopens**: a look whose reader answers that a figure counts what it does not say.

## 2026-12-26: the cold baseline taken out (S1216)

- **Weighed**: a further attempt after 196, 449 T75 and 526 T51, not enough because other: the state's writer was deleted and its
  readers left, 449 T75's warning median brought in two days later;
  and a plain bug in the bound for a full run. No run could reach the baseline for a cold roll cache: write the cache's state again, or
  take the baseline out. The cache kept drawn maps for the Python map engine, and both were deleted (ea5638968e, 444 T39). Nothing
  under `rust/`, `scripts/` or the Makefile writes the state (searched 2026-12-26, `git grep roll-cache`).
- **Taken**: `warm_and_cold_apart` and `class_median_warns` end, with the 549 s baseline and the state in the run record. The GM's ruling
  for separate medians (196's `request.md`) was about two kinds of run, and one kind is left. `done_on_the_median` keeps his 400 s.
- **Taken**: `few_runs_on_the_run`, the part of `warm_and_cold_apart` that still acts. A full run under 5 runs is now unjudged whatever its
  median, as 196's spec, FR-004, has it (S1469, S1472, which were 527 T53 and T59).
- **Rejected**: the state written again. There is no cache to read it from, so it would be one value for every run.
- **Reopens**: `make done` again keeps work between runs, so that its full runs fall into two groups of times.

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
