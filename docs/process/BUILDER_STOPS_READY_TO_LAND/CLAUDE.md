A builder stops only when its task is ready to land, and no agent over its own running shell

Judged at an agent's `SubagentStop`; a held agent keeps working.

- `background_held`: any agent is held, at every review tier and before the other hold, while a background shell it launched
  still runs. Instead: the foreground wait the refusal names, or, for a run that will never end, its `kill`.
- `not_ready_held`: a builder briefed for a started, open task is held while its plan section has no current CLEAR verdict, or
  a found-and-left deferral in it names no filed open task. A build half's builder is not, once its half is handed in
  (`PLAN_REVIEWED_BEFORE_TICK.build_half_later`). Instead: `make decide F= T=`, the review it prints, `make task-add`.

**`not_ready_held` stands aside**:

- `builder_tier_only`: past review-tier `builder`;
- `review_replaced`: asking nothing, for a task whose procedure takes the plan review's place; an answered filing checklist
  lifts the review alone, its deferrals held until filed;
- `review_awaited`: while a plan review the builder launched is out; its notification wakes the builder, judged again then;
- `gate_unanswered`: when the gate gives no answer within `ASK_LIMIT`, 40 s (a GUESS).

**Both holds** stand aside:

- `cap_passes`: a builder past its context cap, 300,000 tokens, stops.

**Escapes**, in the final message, a reason of two words and eight characters or more:

- `escapes_apart`: `STOP_OK="<reason>"` opens `not_ready_held` alone, `BACKGROUND_STOP_OK="<reason>"` `background_held` alone;
  one with less, or no reason, holds the stop.
