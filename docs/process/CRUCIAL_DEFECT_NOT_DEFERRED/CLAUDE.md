A crucial defect of the lane or the tools is put ahead of the other work, or the session says why it can wait

- `deferral_held`: a session's turn does not end on a final message that puts off an open defect of the lane or the tools (`should be
  fixed soon`, `until T58 lands`, `is still open`, `left to the queue`, on a line naming the task). Instead: rank it with the
  `make task-tag ... TAG=blocking` the refusal prints, or give it to a builder with `make builder-brief`. It is held again at each end
  of a turn that says so.
- `lane_and_tools_only`: only an open defect of the lane or the tools is held, by its feature and id, its bare id or its standalone id. The
  task's own line says it is one: a bugfix (`[bugfix]`) whose kind is of the tooling domain (`[kind: local/tooling]`), wherever it was filed,
  as a standalone task or under any open feature. A defect named with no task, a defect of the maps, a task that is no bugfix and one whose
  line gives no kind pass.
- `in_hand_passes`: a task ranked `[blocking]`, one a builder's tree holds, and one already built are not put off. Built is a hand-in that
  stands on `main`, `staging` or `develop`, waiting on its tick or its landing.

The final message alone is read, its quoted words and code blocks left out. A builder's or another agent's message is not read, nor that
of a session the lane's runner or another session started.

**Escape**: a line of the final message starting `DEFER_OK: <why it is not blocking>`, the reason as
`GUARD_ESCAPE_STATES_REASON.reason_floor` asks, for a defect that costs no session anything while it waits. It passes `deferral_held` for
that message, and is logged; with no reason it is refused.
