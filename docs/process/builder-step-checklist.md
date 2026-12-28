# The builder-step checklist

<!-- PROCESS: BUILDER_STEP_WEIGHED.row_judged -->
Load this file when: a change adds to what every builder does, runs, waits for or reads - `make builder-checks`, `make builder-done`, the
builder brief, a file the brief points to, a file of `docs/instructions/builder/` - or `make builder-steps` is red.

The GM, 2026-12-23 (`F516/request/01-2026-12-23-a-hand-in-confirms-it-does.md`, RN-242): a real fault
is seen, a step is added so it cannot recur, and the step's cost, paid by every builder every time, is never weighed against the fault's. Builders are the most time-sensitive part of
the system. So the answer to a new step starts at NO, and each question below is one the step must win.

The answers go in the step's row of `rust/gate/crates/checks/builder-steps.json`, in the field named.

1. **Which fault does it catch?** The fault itself, not "problems". (`catches`)
2. **How often has it happened?** Counted, over a period named, with how it was counted. A fault seen once is not a reason; what it cost
   each time is part of the answer. (`seen`, and in figures `faults`: `what` one of them is, `count`, `days`, `when`, `min_each`, `from`) A program weighs
   them: the count over its days, times the minutes one costs a builder where the step is not there, must come to more than the minutes builders
   wait on the step. Count the fault and not its occasion (a run, a brief). `when`
   is `caught` where the step stopped each, `without` where each came with no such step there, and `despite` where they came with it in force: those show that it does not work, and it is refused. `from` is a file of this
   repository that holds both numbers. <!-- PROCESS: BUILDER_STEP_WEIGHED.worth_weighed -->
3. **What does it cost a day, over all builders?** The minutes of one run times the runs a day, with every wait it can cause: a lock, a
   line, a build slot, a tool built first. A step that waits on another builder is costed at its longest line. Then the memory it holds,
   and for how long. Measured, or a GUESS said to be one. (`minutes_day`, `gb_min_day`, the runs they were counted over in `runs_day`, by the
   first name in `logged`, `measured`)
4. **Does the builder wait on it?** `blocking` where it waits, `parallel` where it goes on with other work meanwhile, `not measured` where
   nobody has looked. (`waited`) The two kinds of minutes are given apart and never added together. Time alone is a reason against a step
   only for the minutes a builder waits; a parallel step is judged on its memory, processor time, tokens and what it catches. That it
   runs beside the work is shown from the logs, never assumed (`shown`): of 67 plan reviews in a day, 61 were dispatched after the
   builder's checks had run, and in the 29 followed whole the builder waited about 75% of the time (the coordinating session's count,
   2026-12-23; RN-243 in the same file).
5. **Why can promotion or validation not do it once for all?** A fault found later and mended there once is cheaper than a check paid by
   every builder, so "validation found it" is no answer (RN-213). The answer that holds: the fault breaks `develop` for others, or its
   mending later costs more than the step does. (`later`)
6. **Does it compile, test or check again what was already done?** If the same content was already answered, it confirms the answer and
   does nothing more.
7. **Can it be narrower?** Only where the change touches what it guards; only the item at fault.
8. **Did the GM have it taken out before?** Look for a row whose `state` is `out`. Such a step returns only on his word, quoted and dated
   in the row's `returned`.
9. **Who approved it?** The GM's words with their date, or the reader's verdict. (`approved`)
<!-- PROCESS: BUILDER_STEP_WEIGHED.should_stated -->
10. **What should it take?** In processor seconds, for one run on a change of a few files, by a sum whose parts a program adds up: each thing it must read, start, compute
   or write, with its size or count and its rate. It is no answer where a thing has no size, or where the figure is what the step takes
   now. Beside it, the processor seconds it takes; at ten times the sum or more, the open task that goes on with it.
   (`should`, `should_sum`, `takes`, `task`) A page that builders read is asked none of the four.

A step added in prose counts: a rule every builder must read or follow is paid for as a command is.

## Who judges it

The author does not. A program weighs the row's figures, and refuses one that does not pay. On the rest, as they land on `staging`, the lane's
runner starts the `builder-step-check` agent, with two questions no figure answers: is the thing counted the fault, and was the step taken out
before. It also notes
what a step repeats or asks of few, which is filed as a task (questions 6 and 7). It files the verdict by
`make builder-step-judged STEP="<step>" VERDICT=adopt|refuse BY=<the agent's id>`; the coordinating session does so where promotion says
nobody was asked. Changing an answer afterward asks for a new verdict.

<!-- PROCESS: BUILDER_STEP_WEIGHED.refused_taken_out_next -->
A step that stood before the list is judged the same way, with its measured minutes and reds beside the row. Refused, it runs on until a
task of its own takes it out or moves it. The row's `task` names that task, and the verdict's command puts it next (`refused_taken_out_next`).

## What holds it

- `make builder-steps` compares the list with what the tree runs. The correctness tier runs it at each promotion of `staging` to
  `develop`; it is never run in a builder.
- Once a day the same run sets what a run of each step took against what its row states a run, the other commands builders are told to run included,
  and tells the coordinating session of each past twice in minutes or in memory, saying whether builders wait on it.
  `make builder-steps-cost DAY=YYYY-MM-DD` prints every step.
