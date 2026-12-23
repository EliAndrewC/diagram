## A builder for each, or one for all (2026-12-05, 468 T200)

- **Weighed**: two builders at once, each with one task's purpose in mind, against one that takes both. For two it was said that they
  work side by side, that one commit would tie two fixes together, and that the second change may be found red only after the first
  repair has begun.
- **Taken**: `later_joins`, `task_by_task`, `open_whether_running` and `others_apart`. The GM ruled it:
  `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`. None of the three holds: each task keeps its own commit, and a late one
  joins.
- **Rejected**: joining only a repair whose builder is running, which leaves out one that has not been started.
- **Reopens**: a joined repair thrown out again because its two fixes were tied together, or one that outgrew its builder, in more than
  1 of the last 10 joined (a GUESS).

## A decision in a long document, or one of its own (2026-12-23, 503 T43)

- **Weighed**: the ruling left in `docs/process/process-decisions/part-9.md`, against a decision the code cites.
- **Taken**: a decision (503 request.md, 2026-12-22).
- **Reopens**: promotion giving up ejection.
- **Measurements**: how often a repair is joined
  - `2026-12-23T17-31-51Z`: of 72 repairs that promotion's red changes made since the rule was built, 5 took more than one, the largest
    5
