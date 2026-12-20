A lane hold is not left standing over waiting hand-ins: the coordinator is told of it once, and reminded once

- `named_at_prompt`: while `make lane-hold` stands, the coordinator's next prompt names it in one line - age, holder, reason, the
  hand-ins waiting, the release command - once, until another hold stands, it is released, or the session's context is compacted.
- `stale_bound`: a hold is due its reminder once it is `LANE_HOLD_STALE_S` old (1800 s, a GUESS) with a hand-in waiting under it;
  this bound is not read under `make pool-pause`.
- `standing_bound`: a hold is due it too once it is `DELIBERATE_STOP_REMIND_S` old (7200 s, a GUESS), whatever waits, paused or not.
- `reminded_once`: the first Stop of the coordinator under a hold that is due is held with that line; this rule holds no later Stop under
  the same hold. A hold whose time cannot be read counts as past either bound.

Each reads the coordinator's session alone: a subagent's prompt or Stop says nothing of a hold.

**Escape**: none, and none is needed. Instead: `make lane-release` where the hold is over; where it is still in use, end the turn again.

Owners: what a hold silences at the Stop, its line at a passing Stop, and `make lane-wait`'s wake at the same 1800 s
`COORDINATOR_KEPT_AWAKE`; the pause `POOL_TREES_KEPT_BUSY`.
