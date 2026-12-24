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
  `between_turns_apart`'s three classes by the prompt that ends the wait (385 T90, plan D111). Of 779 minutes between turns, 319 ended
  in a notification, 103 in a GM prompt within the hour and 357 in one after more than an hour.
- **Reopens**: a gap booked to a task its call does not name, filed as a bug in more than 4 of the last 200 landed tasks (2%, a GUESS).

## 2026-11-21 - compile split out of every run

- **Weighed**: splitting compile out of test runs alone, as the data model said, against out of any run; and tying a build line to its
  run by make target alone, against by target or task.
- **Taken**: any run, `compile_by_crate`, for why.md's reason; and target or task (451 T08): by target alone 567 of 984 compile phases
  matched no run, with the task 170.
- **Reopens**: compile minutes tied to no run, shown in the footnote, past a tenth of the compile minutes in more than 20 of the
  last 200 landed tasks (10%, a GUESS).

## 2026-11-21 - a wait on work booked to its run

- **Weighed**: a wait on work left as one column, against booked to the runs the session's `Stop` names in flight; and, with
  several in flight, which one takes a second.
- **Taken**: the run in flight, `between_turns_apart`, for why.md's reason (451 T09). Each second goes to one run by rank, since the
  wall clock has it once: a command of a named piece, then an agent, then any other command, then a monitor, which nearly
  every `Stop` names; the latest started breaks a tie.
- **Reopens**: a wait booked to the wrong run, filed as a bug in more than 4 of the last 200 landed tasks (2%, a GUESS).

## 2026-11-27 - what a compile is, and which did work

- **Weighed**: counting builds alone, against every compiler invocation; and counting every one alike, against telling the no-op
  checks apart by their span.
- **Taken**: every invocation, each listed with its crates and seconds under its task (`compile_by_crate`), and a no-op told by a span
  under `NOOP_BELOW_S`, a GUESS (`noop_told`; 451 T522, on the GM's question about one task's compiles and test runs). The spans it was
  set from are the first line of `measurements.jsonl`.
- **Rejected**: the listing behind a flag, which would hide what explains the count.
- **Reopens**: the threshold in `docs/process/audits/compile-noop-threshold.md`.

## 2026-11-27 - cargo's word before the span

- **Weighed**: the span as the only sign, against a count written by the check from cargo's own messages.
- **Taken**: the count first and the span where there is none (`noop_told`; 451 T528), for why.md's reason. On that task's own 11 lines
  the two agreed.
- **Rejected**: reading clippy's progress lines for the count, which its quiet passes do not print.
- **Reopens**: the same audit's threshold, one line in ten of a day's compile lines on which the count and the span disagree. It was
  passed on 4 of the 7 days from 2026-12-17, nearly all of them slow no-ops; 522 T65 is to restate the audit or retire the knob.
- **Measurements**:
  - `measurements/results/2026-12-24T07-11-10Z`: of 29,872 compile lines, 747 had no count, all of failed runs, 20 of them under 1.0 s; of the 29,125 with one, 2,773
    disagreed with the span (9.5%).
