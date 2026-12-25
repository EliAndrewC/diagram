A kind of task whose steps are known runs its own written procedure in place of the general plan review and close

- `own_procedure_named`: `[procedure: <name>]` on a task's line sends its builder to `docs/process/procedures/<name>.md`: an Opening check,
  a Working checklist, each step with its pitfall, and a Close-out, in that order. A line with no tag runs the default: the plan section,
  `make decide` and the plan review. So does one tagged `research`, `implementation`, `tooling` or `documentation` while that kind has no
  file. Any other name with no file is refused when the task is filed and when it is briefed.
- `close_out_replaces_review`: a procedure takes the plan review's place only where its Opening check says `replaces: plan review` and its
  Close-out names `make procedure-close`. One that says `replaces: nothing` keeps the plan review. `make quick` and the brief refuse a
  file that says neither, lacks a part or a step, or replaces the review and names no such command.
- `one_procedure_a_brief`: tasks of different procedures are not queued or briefed together, and a task whose procedure replaces the
  plan review is briefed as `KIND=fix` alone.
- `opening_check_first`: the procedure's own opening check runs in `make builder-brief`, before a pool tree is taken. A conversion's is not
  run again for a lane repair, and no procedure's is for a batch's fix-up.
- `one_decision_in_scope`: a conversion names one ident, in backticks, and reaches its directory, the files citing it, their tests and
  the conversion's own records. That scope is read when the brief is asked for. A path its queue entry lists that was never in it is
  refused; one that was in it when listed, and is no longer, is only named.
- `ident_held_at_filing`: `make task-add` holds a conversion's line to that one ident as it files it. A single bare ident is put in
  backticks; anything else is refused, nothing written.
- `queued_at_filing`: the filing also queues the conversion, naming the ident's directory alone. Outside the coordinator's tree it prints
  the `make queue-add` to run there. A task that is a file of its own names the directory in its header instead.

No escape. Instead: mend what the refusal names, or file the task again without the tag, or split it, and the default runs.
