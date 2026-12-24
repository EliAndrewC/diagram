## 2026-11-20: a task's third `make static` is refused (451 T14, 451 D11)

- **Weighed**: `make static` used as the edit loop, 30.8 of a window's tool minutes (451 research R1); the GM approved a crate-scoped
  check while iterating with `make static` once at the end (451's request.md). Where the count starts, and what a run is, were open.
- **Taken**: `third_run_refused` with `STATIC_RUNS_A_TASK` at 2, a GUESS; `whole_task_counted`; `count_from_landing`; and, of
  `reached_runs_counted`, that a call must have run: 1 of 33 such lines in one log and 8 of 340 in another were calls that ran nothing.
- **Rejected**: a count from the last `make task-start`: 48 of 498 started tasks had more than one, so a second start would zero
  the count with no record. Counting every call logged: a call another guard refused would spend a run.
- **Reopens**: the count's refusals and escapes, each taken as a task of its own, pass 2% of the last 500 landed tasks (a GUESS).

## 2026-11-21: the closing checks run at once in the background (451 T55)

- **Weighed**: after their last code edit 39 builders spent 63 minutes on checks in the foreground and 101 idle on their own background
  runs, beside 158 of writing that needs no check's result. For each of the two moments, a refusal or a notice.
- **Taken**: `closing_order_told` as a notice, `foreground_closing_refused` as a refusal with an escape of its own, and
  `make closing-checks` one run for `reached_runs_counted`. Replayed over 451's log, 5 of 55 foreground runs had a result needed at once.
- **Rejected**: refusing the `make decide`: 30 of the 75 firings replayed were a decide in mid-build. A notice for the foreground
  run: the plan review ruled it not legitimate, the figures against a refusal being the decide's alone.
- **Reopens**: `FOREGROUND_OK` escapes, each taken as a task of its own, pass 2% of the last 500 landed tasks (a GUESS).

## 2026-11-21: the closing run is named with its task (451 T86)

- **Weighed**: a bare `make closing-checks` judges the whole tree, and about 12 of a night's closing runs were red only on another
  task's files; the guard's own messages told a builder to start that bare form.
- **Taken**: `third_run_refused`, `foreground_closing_refused` and `closing_order_told` name `make closing-checks T=<task> F=<feature>`,
  read from the call's own event-log line.
- **Reopens**: the task a message names is found to be another's.

## 2026-11-21: an edit already landed is not told (451 T64)

- **Weighed**: 22 of the notice's 127 firings, replayed, were on an edit its task had landed. Three readings of "landed": by the edit's
  task, by the task being decided, or by that task's last landing else its first start.
- **Taken**: `closing_order_told` reads back to the caller's last edit not landed, by the edit's own task.
- **Rejected**: the decide's task: it drops none of the 22, since the main session decides a task not yet landed. Its landing or first
  start: it clears edits by a start, and drops 2 right firings.
- **Reopens**: a notice on an edit that had landed, or none on one that had not.

## 2026-11-22: a bundle is one task to the count (451 T141)

- **Weighed**: small tasks each paying the whole fixed cost of a builder, a closing run and a landing, against working several as one.
- **Taken**: `whole_task_counted`: a bundle's lines are filed under its first task, so its runs count once.
- **Reopens**: a bundle's members are found needing full runs of their own.

## 2026-11-26: the crates are read where the `make` runs (451 T295)

- **Weighed**: the refusal read the crates changed in the session's clone, while a builder's `make` runs in its worktree.
- **Taken**: `third_run_refused` names the crates of the tree the command's `make` stands in.
- **Reopens**: a refusal naming no crate, or another tree's, for a task that changed one.

## 2026-11-26: a run that died before `make static` is no run (451 T286)

- **Weighed**: two closing runs of a fresh tree died at the disk floor and both were counted, so the next start needed `STATIC_OK`.
- **Taken**: `reached_runs_counted`: a closing run naming its own `T=` is counted by the line its script writes as it starts `make static`.
- **Rejected**: counting a bare closing run by such a line too: filed by the tree's marks, it named another task after 198 of 464
  calls, so it would add to another task's count.
- **Reopens**: a dead start is counted, or a run that reached `make static` is not.

## 2026-11-26: the notice names the check its reader runs (451 T308)

- **Weighed**: under the two tiers of checking the notice told a builder to start `make closing-checks`, which its brief forbids, and told the
  main session to run the full checks a second time on work whose batch gate was the check.
- **Taken**: `closing_order_told` names the first tier's `make builder-checks` to a builder, a run of it counting as the check started, and
  the batch landing to the main session with work carried, silent while a landing it started runs.
- **Reopens**: the notice names a command its reader is refused.

## 2026-11-27: a bare closing run is refused (451 T451)

- **Weighed**: a bare `make closing-checks` that died early still cost a run. Refuse it, or tie its launch line to its call. In a week 54
  calls were bare, all on 2026-11-21, and 625 named their `T=`.
- **Taken**: `bare_closing_refused`; it would have fired on none of the 625. Its escape was the plan review's, since every refusal of 451's
  has a recorded one.
- **Rejected**: the tie: a new field on both lines, across the script and two crates, for a form no longer used.
- **Reopens**: `CLOSING_BARE_OK` escapes, each taken as a task of its own, pass 2% of the last 500 landed tasks (a GUESS).

## 2026-11-29: a builder with nothing to write runs its check in the foreground (464 T68)

- **Weighed**: past the review tier `builder`, a builder writes no plan section, so a background check only ended its turn and each stop
  woke the coordinating session for nothing, which the GM questioned (464 T68's line).
- **Taken**: `foreground_closing_refused` passes that builder silently and still holds the main session.
- **Rejected**: a notice to that builder: its brief already says so.
- **Reopens**: the review tier past `builder` gives a builder something to write beside its check again.

## 2026-11-29: a carried batch is the lane's to land (461 T97)

- **Weighed**: the notice sent the main session to `make land`, which was by then refused outside the lane.
- **Taken**: `closing_order_told` says the lane runs the batch gate, and names `make lane-start`.
- **Reopens**: the lane is started or landed by another command.

## 2026-12-01: the limit stays at 2 (472 T01)

- **Weighed**: on 2026-11-22, 23 of 51 tasks needed `STATIC_OK` and 35 third runs were refused, which would call for another limit; under
  the two tiers the escapes had since fallen to 1 a day.
- **Taken**: `third_run_refused` keeps its GUESS of 2, since builders no longer run `make static`.
- **Reopens**: builders run `make static` in their own trees again.

## 2026-12-06: a headless builder is a builder (468 T268)

- **Weighed**: the guard knew a builder by its `agent_id` alone, so a headless one was told the main session's words and refused a
  foreground check; and the notice asked for `make builder-checks` in the background, which another guard moves to the foreground.
- **Taken**: `foreground_closing_refused` and `closing_order_told` know a builder by its transcript, and the notice asks for the
  foreground.
- **Reopens**: a builder is started in a way its transcript does not show.

## 2026-12-24: the decision's rules named (526 T50)

- **Weighed**: the old decision stated the count alone, while its history held the guard's other rules, moved here from the guard table
  (481 T15, 481 T16, 481 T25): leave them unnamed, or name them on the card.
- **Taken**: each named, as the guard's rows already weighed them; none changed.
- **Reopens**: `make closing-checks` is retired (503 T92), which takes `bare_closing_refused` with it and rewrites what the others name.
- **Measurements**:
  - 2026-12-24T20-34-46Z: the guard's rows over 30 days. The count last fired on 2026-12-01, 2,809 landed tasks ago; the foreground rule
    refused 48 calls and was escaped 20 times.
