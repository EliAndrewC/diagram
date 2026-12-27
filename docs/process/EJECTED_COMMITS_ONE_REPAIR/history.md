## A builder for each, or one for all (2026-12-05, 468 T200)

- **Weighed**: two builders at once, each with one task's purpose in mind, against one that takes both. For two it was said that they
  work side by side, that one commit would tie two fixes together, and that the second change may be found red only after the first
  repair has begun.
- **Taken**: `later_joins`, `task_by_task`, `open_whether_running` and `others_apart`. The GM ruled it:
  `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`. None of the three holds: each task keeps its own commit, and a late one
  joins. Answers RN-078 with `later_joins`. Answers RN-078 with `open_whether_running`. Answers RN-079 with `later_joins`.
  Answers RN-079 with `task_by_task`. Answers RN-114 with `later_joins`. Answers RN-114 with `task_by_task`.
- **Rejected**: joining only a repair whose builder is running, which leaves out one that has not been started. 468 T200's own line asked for this
  narrower condition; its builder took the wider one, as the commit that built it says (a0f337f65c).
- **Reopens**: a joined repair thrown out again because its two fixes were tied together, or one that outgrew its builder, in more than
  1 of the last 10 joined (a GUESS).

## A decision in a long document, or one of its own (2026-12-23, 503 T43)

- **Weighed**: the ruling left in `docs/process/process-decisions/part-9.md`, against a decision the code cites. The
  GM's words stood in part 12 of the old rulings files, which 503 T43 moved.
- **Rejected**: left there: the GM saw no reason to keep rulings outside the way every other decision's source, reasons and history are kept.
- **Taken**: a decision (503 request.md, 2026-12-22, "docs/gm-rulings.md goes, its rulings process decisions").
- **Reopens**: promotion giving up ejection.
- **Measurements**: how often a repair is joined
  - `2026-12-23T17-31-51Z`: of 72 repairs that promotion's red changes made since the rule was built, 5 took more than one, the largest
    5

## A repair's task briefed without its repair (2026-12-21, 499 T77)

- **Weighed**: a plain brief of such a task let through, given its `REPAIR=` by the tool, or refused.
- **Rejected**: let through: one repair's tick was refused because its tree had been briefed again without the repair's name.
- **Rejected**: given it by the tool: the brief then in hand named another task too, and would only have been refused later (499 T77's plan
  section, Decisions).
- **Taken**: `briefed_as_its_repair`, with no escape: the task asks that such a brief carry its repair.
- **Reopens**: a task of an open repair that must be worked apart from it.

## Which decision owns that refusal (2026-12-25, 528 T57)

- **Weighed**: this one, `REPAIR_TREE_AT_ITS_REF` and `BUILDER_SCHEDULING_POLICY`.
- **Taken**: this one, by the same rule: one repair, one builder. No behavior changed.
- **Rejected**: `REPAIR_TREE_AT_ITS_REF`: it says what the repair's tree holds once it is briefed.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it orders tasks, and its departures pass on a reason.
- **Reopens**: a repair's tasks shared out among builders.
