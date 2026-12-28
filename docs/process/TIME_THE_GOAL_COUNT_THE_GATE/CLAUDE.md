A speed change aims at time, and the count of work is what refuses

**Refused** at a push that carries engine code, by `make work-budget-review`:

- `count_refuses`: a stage of the map engine whose counted work is past its accepted count or past twice its budget, a hamlet stage only once
  it is accepted. No escape. Instead: make the stage do less work; only the GM's own words raise a figure, by
  `make budget-change`. No timing of an engine stage refuses anything. A make target's time is judged by
  `docs/process/TARGET_TIME_RATCHETED/`.

**Refused** at the hand-in and at the tick, with no escape:

- `unfinished_names_next`: a speed-up whose question 12 does not say how many times above it stands; or that stands ten times or more
  above, or has a rest not accounted for, and names no other task that goes on. Instead: go on, or file that task and write
  `goes on in <id>`: the part done may then land. That the id is an open task is not checked.

- `sum_judged_by_another`: every speed-up, a small change too, shows the sum of what its work should take, and somebody other than its author
  judges it. One that owes no question list writes it in one line, `**Should take.** <each thing, its size or count, its rate, and the sum>; <n>
  times above`; without that line, or with fewer than three figures in it, `make decide` and the hand-in refuse it (`not settled: <what is
  missing>` passes). The judge is the plan's reviewer, or for a small change of a process rule the same agent
  once it has landed, apart from the one that judges the rule; a small one that changes no rule has no judge (`PROCESS_CHANGE_NAMES_ITS_RULE.small_change_judged_at_first_look`). Three things refuse a sum: a
  time with no size or count beside each thing; another's figure without its sum; what the work takes today. One refused after it landed is
  filed as the task that goes on. `make speed-aims COUNT=1` counts it.

**Asked, not refused**, so there is no escape:

- `time_is_the_goal`: a change whose goal is speed, to the engine, a make target, a hook or the gate, is planned and judged by the time
  it saves. A lower count with the same time is no gain: it is a finding that changes what is tried next.
- `timing_two_sided`: a time is taken as evidence from both versions, one after the other by turns, on the same machine. A time of one
  version alone shows nothing.
- `small_change_counted`: a speed-up under ten lines of code owes no run of the old program against the new, where a count on both shows whole
  pieces of work gone (programs started, files read, listings, builds) and nothing else does more. It gives the counts, for question 12 too, and says `not timed`.
  Timed all the same: a change whose count does not fall, one that counts calls inside a program, and one whose seconds are to be told.
- `trial_not_waited_out`: a builder makes no timed trial of a speed-up where a replay or a count has already decided whether the change stays. Any
  other is timed first with one run of each side, times the runs needed. It is not started, or is stopped, where the waiting would pass 10 minutes (a GUESS):
  all the task's trials together, over all its builders: builds made for them, processor seconds and callgrind runs too. None is built at another `opt-level`: its instructions
  are counted, or the debug build of both sides is run. Nor is it where only clock time would tell and the load is
  above the cores; processor seconds, by turns, may be compared then. The change is handed in saying `not timed: <the load, or the
  minutes>`, and its `looks` trigger or a task of its own takes the figure. Past the 10 minutes the builder's next trial is refused (`builder-confine`), where
  its task's type is a speed-up and no measurement; `TRIAL_OK="<reason>"` in the command passes it.
  A replay over past cases, in any task but a measurement, is held to the same 10 minutes and refused alike: where all the cases would take
  longer, a sample is named beforehand and the section says how many of how many; one process judges them all, not a start for each; and it runs beside
  the plan section and the tests, its output read once it is there. The guard knows a replay by a script's name that holds `replay`, and counts a wait on one by its pid;
  callgrind it holds as a replay, in any task but a measurement. A speed-up's `make rust-test` counts while a Cargo.toml stands with an `opt-level` its builder gave it;
  `make builder-checks` never does.
- `own_tool_runs_multiplied`: whoever measures multiplies, before a tool or script of the task's own is run over past data, the runs the task will
  need by the minutes of one, timed on a short window (`measurements.md`, question 2). Past 10 minutes in all (a GUESS) the tool is made quick
  first, or tried on one short window until the rule of what counts stands; that rule is in the section before the first long run, which waits for the
  plan review's word on it where a review is owed (question 3).
- `should_take_worked_out`: whoever makes something faster, reports a cost, or makes a tool that reads logs or transcripts works out first
  what the work should take in time, memory and processor time, from what it must read, keep and print, never from the old figure. Done, they say how
  many times above that it stands and what accounts for the rest. Ten times or more above, or a rest nobody can account for, is not finished.
- `three_times_weighed`: whoever weighs speed work sets three times of the step side by side: on the busy machine, on a quiet one, and what it
  should take. Busy less quiet is the most that less load saves; quiet less should is the most that a better step saves on a quiet machine, and on
  a busy one that times busy over quiet. An estimate of what a task saves names which of the two it draws on and is no larger,
  read of the part the change touches and not of the whole step; the two are never both claimed for one step's same seconds. A step beside
  a slower one saves the task nothing (`speed-ups.md`, question 2).
  The quiet times are kept by step in `docs/process/quiet-times.md`, each with its day and commit. Whoever changes what a step does takes its own again,
  or marks it owed. None is waited for: with no quiet hour the estimate says `no quiet time` and is a guess.
- `shortfall_told_apart`: a speed-up that brings less than was expected is not accepted until whoever looks has asked, in this order, whether each
  part of what was asked for was built, whether each part's own count shows it at work, and only then whether the estimate was wrong, which
  is accepted in writing. The parts and their counts are laid out before the work (`speed-ups.md`, questions 5 and 8).
- `checklist_answered`: whoever plans a task whose goal is speed answers `docs/process/question-lists/speed-ups.md` in the task's plan
  section, where `make task-add` writes its questions for `PERF=1` or `TYPE="Speed-up"`. A task filed with the older performance checklist
  answers that one instead, never both. A task handed in with one of the list's questions unanswered is refused
  (`QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked`).
