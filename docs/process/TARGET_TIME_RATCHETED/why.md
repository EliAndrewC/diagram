`make done` went from a median of 35 s to 148 s in three days and nothing failed. Every run's time was recorded, but nothing compared
one with another. Each step up was small, so no single run looked wrong.

**No `make done` has been judged since 2026-11-10.** Only a run with `FULL=1` can be, and none is on record since the gate was rewritten
in Rust: nothing starts one. No `make done` of any kind has run since 2026-12-22, when the GM switched off validation, which runs it before
main. What slows the gate from day to day is watched by `finished_tasks_looked_at`, in promotion's figures.

- `slower_fails`: covers the targets with an armed row, at the end of a green run. A failed run's time says where it stopped, not
  what the target costs, and a run answered from an earlier green did no work, so neither is counted. The case for a longer time that
  is right and permanent is a moved baseline (`baseline_pinned`); there is no token to pass one run. `make audit` shows the past
  runs, and `make test-times CRATE=<dir>` times a crate's tests.
- `quick_on_the_run`: 15 s is the GM's number, given when `make quick` took 11 s, and he spoke of a single run. The target's times
  are close together, so one run is a fair sample. A run that built a tool is left out, since its
  time is the compiler's, and so is one inside `make done`, which feature 375 left unjudged.
- `done_on_the_median`: `make done` shares the host with other sessions, and its times ran from 25 s to 334 s. Judged by the run,
  many normal runs would have failed, and a check that fires on correct work is soon ignored. The window is 25 because the first
  baseline was the median of 25 runs, so bar and baseline describe the same runs. 45 s at a baseline of 35 s is the GM's
  number, and he spoke of a run, so the median ends there. The baseline is 400 s, which gives a ceiling of
  520 s. It was measured on the Python gate and goes on judging the Rust one, for no full run of that exists to measure. The GM was offered
  `make done` left unjudged and declined, since a target nobody judged is how the slowdown went unnoticed. A new number comes from green
  full runs, and one materially off 400 s goes to him.
- `full_runs_only`: an incremental run does only what the change calls for, so its time measures the change and not the target.
  Every run without `FULL=1` reuses the results of crates that did not change, so it is no full one. It covers `make done` alone.
- `few_runs_on_the_run`: under 5 runs the run stands in for the median, so that a target with no history is still judged; no source
  explains why it is 5. That holds at reference scope alone, which is `make done` without `FULL=1`: the baseline was measured there, and
  a full run does more work, so it would fail with nothing slower in it. Each run is recorded before the median is asked for, so
  the first full run's median is its own time: the count of runs decides, never an empty median.
- `ceiling_derived`: the formula gives the GM's two numbers from the two times he reasoned from: 15 s from 11 s and 45 s from 35 s.
  That is the ground for using it on a target he has not named. His number caps it, or a baseline that crept up would loosen the
  bar just as the slowdown began. `make done` is outside the cap while its baseline is above 35 s, as 45 s would then fail every run.
  `make quick`'s 15 s stands at any baseline: its row names none for the ceiling to wait for.
- `baseline_pinned`: a committed number stays put until someone says why it should move, so a slowdown shows against it. A lowered
  one owes its reason too, or a bar gets pinned to one lucky run. The test reads the reasons in the table as they stand (`reason`)
  and compares no number with an earlier one. The decision asks for an ordinary
  reviewed edit and nothing more. No source explains the 5 words. A number outlives
  the thing it measured: the Python gate's stood for weeks over the Rust one, and nobody was asked. So the recipe itself asks.
- `quick_net_of_load`: other sessions' work on the host pushed `make quick` past 15 s with nothing slower in it. A fixed
  calculation is timed on as many threads as the target's workers (6 unless set) and compared with its pinned time. 6 was measured
  on 2026-10-04 as the smallest worker count within 10% of the fastest median. The pinned time was decided as 0.12 s, measured at
  a load average of 1.0. The Rust loop is pinned at 0.116 s for 300,000,000 steps, measured on 6 threads at a load average of 7 on
  the 22-CPU host. Under load the calculation slowed 2.24 times and a test suite 2.13 times, so it tracks. It does not always: one unchanged `make quick` came to
  3.7 to 36 s net at slowdowns of 2.43 to 11, two of seven runs over the ceiling. The bound of 2.24 stands under the least of them. The floor of 1 keeps a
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
