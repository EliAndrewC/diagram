A crucial defect of the lane or the tools is put ahead of the other work, or the session says why it can wait

- `deferral_held`: a session's turn does not end on a final message that puts off an open defect of the lane or the tools (`should be
  fixed soon`, `until T58 lands`, `is still open`, `left to the queue`, on a line naming the task). Instead: rank it with the
  `make task-tag ... TAG=blocking` the refusal prints, or give it to a builder with `make builder-brief`. It is held again at each end
  of a turn that says so.
- `lane_and_tools_only`: only an open task of the lane's or the tools' own features is held, by its feature and id or its bare id. The
  code knows those features by number, 461 (the landing lane) and 464 (its checks). A defect named with no task, a task of any other feature
  and a standalone task pass.
- `in_hand_passes`: a task ranked `[blocking]`, one a builder's tree holds, and one already built are not put off. Built is a hand-in that
  stands on `main`, `staging` or `develop`, waiting on its tick or its landing.

The final message alone is read, its quoted words and code blocks left out. A builder's or another agent's message is not read, nor that
of a session the lane's runner or another session started.

**Escape**: a line of the final message starting `DEFER_OK: <why it is not blocking>`, the reason as
`GUARD_ESCAPE_STATES_REASON.reason_floor` asks, for a defect that costs no session anything while it waits. It passes `deferral_held` for
that message, and is logged; with no reason it is refused.
