---
kind: adopted
title: a changed setting is judged by its figures before and after, and the word says how sure it is
for: a setting stays or goes by what it did, and a difference that chance could make is never read as one
measured: 2026-12-28
measurement: the first four trials in l7r-lane/trials.jsonl, set on 2026-12-27 - each was looked at 5 s after its time or less, and none was left without its line. No verdict has yet been held against what came later
command: make trials; make how-sure MATTERS=<n>
falsifier: a word of BETTER or WORSE that a longer run turns over, or a trial closed with no judgment
threshold: 1 in 5 of the first twenty trials, either way (GUESS)
cost: a low-priority reading of the logs once a trial, building nothing
last-audited: never
cadence-days: 30
covers: KNOWN_DAYS
covers: GIVEN_UP_S
covers: LATE_S
---

529 T10 and T11; the rules are `SETTING_CHANGED_WITHOUT_TASK.unsure_keeps_higher` and `.trial_looked_at`, and what was weighed stands in that
decision's `history.md`.

<!-- PROCESS: MECHANISM_ARRIVES_WITH_AUDIT.threshold_constant -->
- `KNOWN_DAYS`, 7, a GUESS (`rust/gate/crates/trials/src/measure/how_sure.rs`): the days before the first period from which the usual scatter is read. A
  week holds each hour of the day and each day. Too long where the week holds a change that widened the scatter.
- `GIVEN_UP_S`, one day, a GUESS (`setting_trials/look.rs`): a trial that still cannot be read so long past its look is closed, not judged.
- `LATE_S`, 4 hours, a GUESS (`lane_dispatch`'s `dispatch/run/trials.rs`): a trial with no line so long past its time is filed as a task.

**The form of a trial.** Its entry's `falsifier` names, before it starts, what should get better and at least one thing that must not get
worse, each with its figure: no single measure is the aim (`NO_SINGLE_MEASURE_IS_THE_AIM.second_thing_named`).
