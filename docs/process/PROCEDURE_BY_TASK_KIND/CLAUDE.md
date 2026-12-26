A kind of task whose steps are known runs its own written procedure in place of the general plan review and close

- `own_procedure_named`: `[procedure: <name>]` on a task's line sends its builder to `docs/process/procedures/<name>.md`: an Opening check,
  a Working checklist, each step with its pitfall, and a Close-out, in that order. A line with no tag runs the default: the plan section,
  `make decide` and the plan review. A name with no file is refused at the filing and the brief, but for four that run the default.
- `close_out_replaces_review`: a procedure takes the plan review's place only where its Opening check says `replaces: plan review` and its
  Close-out names `make procedure-close`. `make quick` and the brief refuse a file that does not say whether it does, lacks
  a part or a step, or replaces the review and names no such command.
- `one_procedure_a_brief`: `make queue-add` and `make builder-brief` refuse tasks of different procedures together, and the brief refuses
  any kind but `fix` for a task whose procedure replaces the plan review.
- `opening_check_first`: the procedure's own opening check runs in `make builder-brief`, before a pool tree is taken. A conversion's is not
  run again for a lane repair, and no procedure's is for a batch's fix-up.
- `one_decision_in_scope`: a conversion names one ident, in backticks, and reaches its directory, the files citing it, their tests and
  the conversion's own records. That scope is read when the brief is asked for, and a path its queue entry lists that was never in
  it is refused.
- `ident_held_at_filing`: `make task-add` holds a conversion's line to that one ident as it files it. A single bare ident is put in
  backticks; anything else is refused, nothing written.
- `queued_at_filing`: the filing also tells the scheduler what the conversion changes: the ident's directory alone, in the `touches` of
  the task's file. It writes no queue entry.

No escape. Instead: mend what the refusal names, or file the task again without the tag, or split it, and the default runs.
