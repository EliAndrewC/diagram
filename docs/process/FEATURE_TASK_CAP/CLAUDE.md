A feature holds fewer than 100 tasks: a full one stays open and takes no more, and its next tasks go to a successor

- `task_cap`: `make task-add` refuses the filing that would be a feature's 100th task, and writes nothing. Every id the feature holds
  counts, open, done or withdrawn, filed in it or moved into it, and so does an id reserved for it; one moved out does not. The 100 is
  the GM's round figure, not measured. Instead: file in the successor the refusal names, or, where the spec's `**Successors**:` line
  names none that is open, claim one (`make claim SLUG=<slug>`), have it recorded on that line by a spec amendment, and file there.
- `standalone_named`: where a filing by hand is refused under `task_cap` or `closed_takes_none`, the refusal also prints the command that
  files the same words as a standalone task, which no cap counts. A program's filing is not given it.
- `full_left_open`: a feature at its cap is not closed and none of its tasks is moved. It closes when its own tasks are done.
- `closed_takes_none`: `make task-add` refuses any task in a feature whose spec's `**Status**:` begins with Done, Superseded by or
  Withdrawn, whatever its count. Instead: as under `task_cap`.
- `moved_only_at_close`: `make task-move` carries every open task of a feature into its successors, under new numbers, so that the
  feature can close. It is for a feature the GM asks to close.
- `general_to_standalone`: with `TO=standalone`, `make task-move` turns the open tasks of a general feature, one named
  `lane-builder-followups` or `task-procedures-by-kind` with or without a number after it, into standalone tasks, which no cap counts. A
  task that a builder's tree or a waiting hand-in holds stays until it is let go.
- `one_task_moved`: `make task-move T=<task> F=<feature or standalone> TO=<feature or standalone>` moves one task. The feature it leaves
  closes only where that was its last open one (`FEATURE_CLOSES_WITH_REPORT.last_task_moved_away`). Its file, reviews, holds and queue place go with it, and every wait that names it, and every wait of its own, still holds. Refused, with
  nothing written: a task a builder's tree or a waiting hand-in holds, and a feature that is closed or full. Instead: move it once that
  work has landed, or into another feature.
- `successor_part_filled`: the move fills each successor to 50 tasks at most (a GUESS), its own among them, and never to the cap,
  whatever the fill is set to. The rest go to a further successor, which the move claims.
- `old_reference_followed`: a moved task's old reference goes on working. The move writes old and new in `specs/task-map.tsv`, and what
  reads a task reference follows it there, through as many moves as it has made.

No rule has an escape. `TASK_CAP` and `TASK_FILL` are each set in one place, `rust/guard/shared/records/src/features.rs`.
