# AGENT_STALL_REPORTED: a background agent that stalls is reported to the session

## The decision

A background agent whose transcript ends on a tool result, unchanged for 5 minutes, is reported at the session's next prompt and, under a `Monitor`, within the turn, so a stall is seen rather than waited on. The row dates it to the GM, 2026-08-28; no record of his words for it was found (a `grep` of `specs/*/request.md` and `docs/gm-rulings.md`, 2026-12-07), so it is labeled a convention, the reading of the row.

## Its guards

| rule | mechanism |
|---|---|
| a background agent that stalls (transcript ends on a tool_result, unchanged 5 min) is REPORTED at the next prompt and, under a `Monitor`, mid-turn (GM 2026-08-28) | [`scripts/hooks/agent-stall-hooks.sh`](../../../scripts/hooks/agent-stall-hooks.sh) `prompt` / `watch`; `tests/hooks/test-agent-stall-hooks.sh` (12 cases) |
