A session steps back over each hour it works on one feature, and an outside reviewer rules on it

The step-back and every review unit then owed come due together, at the feature's hourly checkpoint. The round arbiter is the
reviewer. From a bundle of the session's own record of the hour it judges whether the session is going in circles or packing against
an unresearched number, whether a step or a guard is worth a fix, and what the GM should see (its questions:
`docs/process/reviews/round-arbiter-hour.md`). Its ruling, `continue` or `change-route`, binds as
`ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds` says, and a tooling fix it names is held by that decision's `fix_held`.

- `hour_of_work`: the checkpoint is due after 3,600 s of work on the feature (the GM's figure) since its start or its last checkpoint.
  Waits for the GM are left out, and so is the part past 20 minutes (a GUESS) of any other idle gap. With no live feature there is none.
- `opened_past_hour`: once it is due, `make done` and every agent dispatch are refused until the step-back is opened. Instead: run
  `make step-back` and dispatch `round-arbiter` on the bundle it builds. The `round-arbiter` dispatch passes, and so does a dispatch
  within 5 s (a GUESS) of one admitted, a gate never.
- `tick_held`: once it is due, `make tick` holds until the step-back is ruled and each review unit owed when it opened is dispatched, answered or no
  longer owed. Instead: dispatch the round arbiter, then each unit by the prompt `make verify` writes, and tick.
- `ruling_restarts_hour`: the recorded ruling closes the checkpoint, and the next hour counts from when it was opened.
- `switch_suspends`: while `docs/settings/step-back.json` reads `off`, as it has since 2026-10-21, no rule above holds anything, and
  review units come due as their own decisions say. `make step-back-on REASON="<why>"` resumes it, `make step-back-off REASON=`
  suspends it, a reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks kept with who and when.

No escape: only the switch lifts it, for every session at once.
