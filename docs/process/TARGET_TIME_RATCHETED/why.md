`make done` went from a median of 35 s to 148 s in three days and nothing failed. Every run's time was recorded, but nothing compared
one with another. Each step up was small, so no single run looked wrong.

**The code judges neither target today.** Nothing asks the check about `make quick`, and `make done` marks every run incremental, so
`full_runs_only` passes over all of them. The rules below stand as decided, and the fault is filed.

- `slower_fails`: covers the targets with an armed row, at the end of a green run. A failed run's time says where it stopped, not
  what the target costs, and a run answered from an earlier green did no work, so neither is counted. The case for a longer time that
  is right and permanent is a moved baseline (`baseline_pinned`); there is no token to pass one run. `make audit` shows the past
  runs, and `make test-times CRATE=<dir>` times a crate's tests.
- `quick_on_the_run`: 15 s is the GM's number, given when `make quick` took 11 s, and he spoke of a single run. The target's times
  are close together, so one run is a fair sample. The Makefile, while it judged `make quick`, left out a cold run and one of all
  tests; no source explains that boundary.
- `done_on_the_median`: `make done` shares the host with other sessions, and its times ran from 25 s to 334 s. Judged by the run,
  many normal runs would have failed, and a check that fires on correct work is soon ignored. The window is 25 because the first
  baseline was the median of 25 runs, so bar and baseline describe the same runs. 45 s at a baseline of 35 s is the GM's
  number, and he spoke of a run, so the median ends there. The baseline is 400 s today, which gives a ceiling of 520 s.
- `full_runs_only`: an incremental run does only what the change calls for, so its time measures the change and not the target.
  It covers `make done` alone.
- `warm_and_cold_apart`: a run that finds no roll cache draws its maps again and takes far longer, so one median over both kinds
  describes neither. The baselines are 400 s warm, the GM's figure, and 549 s cold, the median of five runs, one of them inferred. The
  unknown state takes the warm baseline because it is the stricter: passing an unknown would switch the check off. Under 5 runs
  the run stands in for the median, so that a state with no history is still judged; no source explains why it is 5. That holds at
  reference scope alone, which is `make done` without `FULL=1`: every baseline was measured there, and a full run does more work, so
  a cold one would fail with nothing slower in it. The spec that set warm and cold runs apart
  leaves a full run under 5 runs unjudged. The code falls short twice. Nothing writes the state, so every run is of
  unknown state. And a full run is passed under 5 runs only where its median is empty, but each run is recorded before the median
  is asked for, so the first green one could be refused on its own time. Both faults are filed: `history.md`'s entry of 2026-12-24
  names the spec's requirement and the two tasks.
- `class_median_warns`: refusing on this median would be a new refusal on a time, which the GM's ruling of 2026-10-26
  against timings as a gate rules out. It covers that one median. A median over all runs still refuses, and so does a run judged
  by itself.
- `ceiling_derived`: the formula gives the GM's two numbers from the two times he reasoned from: 15 s from 11 s and 45 s from 35 s.
  That is the ground for using it on a target he has not named. His number caps it, or a baseline that crept up would loosen the
  bar just as the slowdown began. `make done` is outside the cap while its baseline is above 35 s, as 45 s would then fail every run.
  The code has no cap for `make quick` once its baseline is over 11 s: at 12 s it would allow 16 s. That fault is filed.
- `baseline_pinned`: a committed number stays put until someone says why it should move, so a slowdown shows against it. A lowered
  one owes its reason too, or a bar gets pinned to one lucky run. The test reads the reasons in the table as they stand (`reason`,
  and `reason_cold` for the cold baseline) and compares no number with an earlier one. The decision asks for an ordinary
  reviewed edit and nothing more. No source explains the 5 words.
- `quick_net_of_load`: other sessions' work on the host pushed `make quick` past 15 s with nothing slower in it. A fixed
  calculation is timed on as many threads as the target's workers (6 unless set) and compared with its pinned time. 6 was measured
  on 2026-10-04 as the smallest worker count within 10% of the fastest median. The pinned time was decided as 0.12 s, measured at
  a load average of 1.0. The Rust loop is pinned at 0.116 s for 300,000,000 steps, measured on 6 threads at a load average of 7 on
  the 22-CPU host. Under load the calculation slowed 2.24 times and a test suite 2.13 times, so it tracks. The floor of 1 keeps a
  quiet host from tightening the bar. It is timed only at 15 s or over, so a faster run pays nothing. `make done` is outside it:
  the load question was put for `make quick` alone, and a median already absorbs one loaded run.
- `short_for_many`: each kind of map converted adds maps to draw and checks to run, so the time is watched as it grows. Sessions are to work side by side, each relying on `make done`, and a time that is short only on an idle host does
  not give them that. The ceilings do not say this: they stop a target from getting slower, and one pinned slow stays slow and passes.
  The rule covers `make done` alone, the target the GM named. He gave no figure for a reasonably short time, so none is made up here.
  It stops where a shorter run would take more memory than the sessions can share, which `MEMORY_BOUGHT_WITH_TIME` decides.
- `target_is_a_row`: the GM wanted the longer tests to have the same check in time, but not to run them then, since they ran on paid
  machines. So `test-full` has its row, switched off. A row needs a measured baseline before it is armed.
- `finished_tasks_looked_at`: the ratchet judges a target by its own time, and a builder's work is not one target: its minutes differ with the task,
  which hid a rise of 3.6 times. So each task is held to what its own change needed: a crate it neither changed nor stands on a change of was
  compiled for nothing, however large the task. It covers a task that a builder of the pool finished, and not the hand-in's own time.
  Promotion's figures are each a change's, for the GM's reason of 2026-12-26: "greater build efficiency means more changes in each promotion,
  so theoretically promotion might get "worse" in terms of taking longer because of greater efficiency", and builders must not be made less
  efficient to "improve" it.
  The limits come from what the work should take, for a bar that follows the runs is carried upward with them.
- `turns_counted_in_two`: the GM's words: with other faults about, the session may rightly be woken more often than he wants, "in which case those other
  bugs need fixing but the chattiness is correct". One count would press on the waking and hide them. 2 an hour is his "compromise we can live with
  given the current brittleness of the system"; in a perfect one both would be none.
