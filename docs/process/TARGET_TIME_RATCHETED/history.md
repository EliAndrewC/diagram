## 2026-08-30: a slower target fails (feature 171)

- **Weighed**: how to notice a target that slows in small steps, after `make done` went from 35 s to 148 s at the median in three
  days: a fixed limit, a bar that follows recent runs, or a pinned baseline with a ceiling over it (171's spec, FR-001 to FR-010; the
  GM's words, 171's `request.md`).
- **Taken**: `slower_fails`, `baseline_pinned`, `ceiling_derived` and `target_is_a_row`, for `why.md`'s reasons. `quick_on_the_run`
  at the GM's 15 s, its baseline 11 s.
- **Taken**: `done_on_the_median`, 171's D2, ratified by the GM on the condition that it ends at the 35 s baseline. Of the last 25
  green runs, 7 were at or over the 201 s ceiling. The first baseline was 155 s (D1), ratified to be pinned again once real runs
  existed.
- **Rejected**: a fixed limit. One set on 2026-08-24, at about 350 s, would still have passed at 135 s, four times the best.
  `make quick` ran in 11 s under a limit of 60 s.
- **Rejected**: a bar following a rolling median. Twenty small steps carry it upward with them.
- **Rejected**: leaving `make done` unarmed until its speed settled. An unarmed target is how the slowdown went unseen.
- **Rejected**: a review ladder for a moved baseline, as the performance checks had. The written reason was judged enough.
- **Reopens**: 5 or more of the last 50 landed tasks stopped by a ceiling with nothing found slower (a GUESS).

## 2026-08-31: `make done` pinned at 310 s (feature 174)

- **Weighed**: whether 155 s still measured the target, once the gate's test phase ran the full suite on both its branches.
- **Taken**: `baseline_pinned` moved to 310 s, the cleaner of two runs measured, 310 s and 622 s, both sharing the host with
  other test runs.
- **Rejected**: leaving the row unarmed until an idle run existed. A loose bar was judged better than none.
- **Reopens**: a run on an idle host.

## 2026-09-06: `make done` pinned at 400 s (feature 192)

- **Weighed**: the gate red on its own median, and the cause known: maps were drawn twice, so a cold run took about 800 s
  and a warm one about 400 s (191's research, R7).
- **Taken**: `baseline_pinned` moved to 400 s, the warm cost, on the GM's word (192's `request.md`), with the second drawing removed.
- **Rejected**: 385 s, pinned the same day from a fresh median and put back. A baseline moved to chase a measurement, its cause
  unknown, is what the rule forbids.
- **Reopens**: a warm cost materially other than 400 s, which goes to the GM.

## 2026-09-06: warm and cold runs judged apart (feature 196)

- **Weighed**: a median of 522 s against a 520 s ceiling, over runs of both cache states (196's spec, FR-001 to FR-004; the GM's words,
  196's `request.md`).
- **Taken**: `warm_and_cold_apart`, the cold baseline 549 s, the session's number and not the GM's: the median of 522, 544, 549, 610 and
  651 s, the 549 inferred.
- **Rejected**: passing a run whose state has too few runs. None of the 507 runs on record carried a state, so the check would have been
  off for hours to over a week.
- **Rejected**: counting a run of unknown state as warm in the medians. It would mix cold runs into the warm median.
- **Rejected**: pinning a fresh median once more, one of the three ways put to the GM.
- **Reopens**: a fuller sample of cold runs that moves 549 s materially.

## 2026-09-07: short enough for several sessions at once (joined by 516 T84)

- **Weighed**: whether holding `make done` at its baseline is enough, when several sessions rely on it at once. The GM asked for a run
  short enough for that: `specs/503-top-level-tidy/rulings-2026-09-07.md`, "Several sessions at once rely on make done finishing fast".
- **Taken**: `short_for_many`. The other half of his words, no overload of the machine, is `MEMORY_BOUGHT_WITH_TIME`'s. That a change
  is argued with measurements is the session's wording, from `docs/process/efficiency-tooling.md`, not his.
- **Reopens**: the GM naming a time for it, or the sessions moved to machines of their own.

## 2026-09-07: incremental runs left out (feature 207)

- **Weighed**: what the ceiling means once the gate runs only the tests a change reaches. 207's spec, FR-012, states the choice
  alone: it records no other option and no reason.
- **Taken**: `full_runs_only`, for `why.md`'s reason.
- **Reopens**: no full run among the last 50 landed tasks (a GUESS). This is met today: see the last entry.

## 2026-10-27: `make quick` judged net of the host's load (feature 440)

- **Weighed**: `make quick` failing at 15 s on a loaded host (440's spec, FR-007; approved by the GM, 440's `request.md`). What to
  measure the load by: a calculation loop, or the tests' own CPU time (440's `research/quick-calibration.md`). No other option is
  recorded.
- **Taken**: `quick_net_of_load`, for `why.md`'s reasons, the ceiling and the baseline unchanged. The loop was pinned at 0.12 s.
- **Rejected**: the tests' CPU time as the measure. It doubled under load as well, the physical cores being shared.
- **Reopens**: the loop and a test suite slowing by clearly different factors under one load.

## 2026-11-09: the check rewritten in Rust (449 T75)

- **Weighed**: a median of one cache state had never reached the check, because the old command line dropped the state. The rewrite passes
  it, by the ruling `ask:449-T75-gatecost-class`, so such a median could now refuse.
- **Taken**: `class_median_warns`.
- **Taken**: `quick_net_of_load`'s loop pinned again, at 0.116 s for 300,000,000 steps, because the Rust loop is about 100 times
  faster than the old one. The length was chosen to take the old loop's time. Both reasons are 449 T75's plan's
  (`specs/449-rust-codebase/archive/plan-done/003-T050-T75.md`, "THE CALIBRATION LOOP IS RE-PINNED"), and the measurement is the
  row's `calibration_reason` in `docs/settings/ratchets.json`. It is the session's choice: no ruling is recorded for the new pin.
- **Rejected**: reproducing the empty median. It would write a known fault into new code.
- **Reopens**: a ruling of the GM's that these medians refuse.

## 2026-12-07: the decision gets its own directory

- **Weighed**: a guard table row that held three of feature 440's changes: the landing stopped early on a claims refusal, `make quick`
  judged net of load, and a rewritten line spared by the stale-terms search (481 T12).
- **Taken**: `quick_net_of_load` alone is this decision's. The other two are `docs/process/CLAIMS_REFUSAL_ROUTED_EARLY/`'s and
  `docs/process/STALE_TERMS_SEARCHED/`'s, and neither is stated here.
- **Reopens**: either of those two decisions retired, or found not to state its rule.

## 2026-12-24: the rules named, and the code found to judge nothing (526 T51)

- **Weighed**: whether the card states what was decided or what the code does. `make quick`'s call to the check was deleted with
  its Python tests (449 T78), and `make done` has marked every run incremental since the same day (449 T70). The code that wrote
  the roll cache's state was deleted with the Python map engine (ea5638968e, 444 T39), so no run has a known state and the cold
  baseline is never reached. A `FULL=1` run under 5 runs of its state is unjudged by 196's spec, FR-004, which relied on an empty
  median; the Makefile records the run before it asks for the median, so the check could refuse it. No source weighs any of the
  four as a change to this decision.
- **Taken**: every rule as decided. The two dead calls are filed as 526 T68, the missing cap in `ceiling_derived` as 526 T71,
  and in `warm_and_cold_apart` the unwritten cache state as 516 T42 and the full run judged too early as 527 T53.
- **Rejected**: calling the decision retired. No ruling drops it by name. The GM's standing rule of 2026-10-26 (recorded in
  `ask:449-T75-gatecost-class`) ends the use of timings as a gate, with no exception named, and
  `docs/process/performance-checklist.md` says his ruling of 2026-08-30 stands beside it.
- **Rejected**: the text brought to the code. It would accept what the faults do: `make done` can get slower without limit and still
  end green, the ratchet printing only "not judged"; once quick's baseline is moved past 11 s, a quick run of 15 s or more can pass.
- **Reopens**: the GM ruling that a make target's time refuses nothing either.
- **Reopens**: a full `make done` judged on its 25-run median fails at the ceiling, and the look into it finds no phase slower, only
  other sessions' load on the host (526 T68).
- **Reopens**: quick's baseline is moved to 12 s or more for added checks the GM wants, and he rules that a quick run over 15 s is
  then to pass (526 T71).
- **Measurements**:
  - `measurements/results/2026-12-24T20-50-00Z/`: since the last recorded verdict, 2026-11-10T05:25:55Z, all 665 green `make done`
    runs were incremental, so none was judged. Of 5,959 green `make quick` runs, 822 took 15 s or more, raw. In all the check had
    recorded 395 passes and 42 refusals.

## Where the code and the text disagreed at the close-out (526 T51, drift run 3)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `verdict` in `ratchet.rs` (527 T59): CLAUDE.md `warm_and_cold_apart` says that with fewer than 5 runs of its state a `FULL=1` run "is not judged", but `class_runs < min_class_runs && scope == Some("reference")` changes only a reference run.
- **Taken**: `warm_and_cold_apart` as it stands, for `why.md`'s reason (196's spec, FR-004). 527 T59 files the same fault as 527 T53,
  which the 2026-12-24 entry names.
- **Rejected**: the text brought to the code: it would accept what the faults do: the first green full run of unknown cache state can be refused on its own time against a baseline measured at reference scope, with nothing slower in it.
- **Reopens**: a `FULL=1` run with under 5 runs of its cache state goes unjudged, and the time it took is later traced to a real slowdown that its median would have caught (527 T59).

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
