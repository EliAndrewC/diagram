## The session told of a message it was sent mid-turn (2026-12-10, 477 T353)

- **Weighed**: when to speak: at every such message, or only where no text followed it; and what the notice says of the message. The
  GM's words are in `specs/477-lane-builder-followups/request/01-2026-12-08-a-task-s-box-ticks-when-it.md`.
- **Rejected**: only where no text followed: the message of 13:25Z that day had a line after 82 s, which was of progress, and its answer
  after 315 s (477 T353's plan section, from the session's transcript).
- **Rejected**: the time alone: the wording's review found that it does not say which message is meant (477 T353's plan
  section records it: the message-check failed that wording on fidelity).
- **Taken**: `mid_turn_message_told` and `text_is_no_bar`.
- **Reopens**: the GM saying again that a message went unacknowledged.

## An ident of its own (2026-12-25, 528 T29)

- **Weighed**: which decision owns the notice: `TOOL_CALLS_BATCHED`, `COORDINATOR_ONLY_ORCHESTRATES`, `GM_ESCALATIONS_FILTERED`,
  `FINISHED_RUN_REPORTED`, or an ident of its own.
- **Rejected**: `TOOL_CALLS_BATCHED`: one guard gives both notices, but that one spares calls, and this one asks for a line whatever the
  count.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says which work the session hands off. A session that hands all of it off can still
  leave a message unacknowledged.
- **Rejected**: `GM_ESCALATIONS_FILTERED`: it holds back what the session puts to the GM, and an acknowledgement puts nothing to him.
- **Rejected**: `FINISHED_RUN_REPORTED`: it too tells the session a thing once, but so that a run is not misreported.
- **Taken**: this ident; no behavior changed. The notice lost with a refused call is filed as 527 T82.
- **Reopens**: messages told with no line in time coming to over 5% of the last 500 landed tasks, each such message taken as a task
  of its own, which is a bound: the most tasks it can be. Both figures are a GUESS, set against the run's 38 of 202 messages told.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-46-00Z/` - from 2026-12-12 to 2026-12-25, a line came in time after 164 of 202 messages told, and
    after 48 of 69 in the two days when the guard took the coordinating session for another's child and told it nothing (mended by 502
    T36). 15 were not told because their call was refused.

## A notice lost with a refused call is told on the next (2026-12-26, S1482)

- **Weighed**: a further attempt after 522 T52, not enough because it moved the mark of `finished_run_hooks` alone. When a message counts as
  told: when the guard decides to tell it, or when the call it is told beside has passed every guard.
- **Rejected**: when the guard decides: another guard's refusal drops the notice, and the message was then never told, 15 times from
  2026-12-12 to 2026-12-25 (the run in the entry above).
- **Taken**: `mid_turn_message_told`, its words unchanged: the message is recorded as told once the call passes.
- **Reopens**: a message not told because its call was refused, at a look at S1482's figures.
