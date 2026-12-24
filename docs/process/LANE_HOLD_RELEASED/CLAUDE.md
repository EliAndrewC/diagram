A lane hold stops the lane's runner and is not left standing over waiting hand-ins: told once, reminded once

- `runner_held`: while a hold stands no lane runner starts - a hand-in is committed and queued and starts none, `make lane-start`
  starts only the correctness tier's runner, and a running runner ends between batches, its batch in flight finished. The correctness
  tier's goes on, starts the pool's builders and follows `develop`'s tools.
- `wind_down_parks`: a wind-down hold - `make lane-hold WIND_DOWN=1`, or any hold standing under `make pool-pause` - has the runner
  park its batch in flight at its next safe point and start no builder, the batch left open for the release.
- `release_starts_runner`: `make lane-release` starts the lane's runner where a hand-in waits or a batch is open.
- `hand_landing_holds`: a hand landing places the hold at its start where none stands and lifts what it placed at its end, red or
  green, a hold standing before it left standing; `make land-stop` lifts the hold of a landing it stopped once that landing has ended.
- `unparsed_is_hold`: a hold file that does not parse is a hold.
- `named_at_prompt`: while `make lane-hold` stands, the coordinator's next prompt names it in one line - age, holder, reason, the
  hand-ins waiting, the release command - once, until another hold stands, it is released, or the session's context is compacted.
- `stale_bound`: a hold is due its reminder once it is `LANE_HOLD_STALE_S` old (1800 s, a GUESS) with a hand-in waiting under it;
  this bound is not read under `make pool-pause`.
- `standing_bound`: a hold is due it too once it is `DELIBERATE_STOP_REMIND_S` old (7200 s, a GUESS), whatever waits, paused or not.
- `reminded_once`: the first Stop of the coordinator under a hold that is due is held with that line; this rule holds no later Stop under
  the same hold. A hold whose time cannot be read counts as past either bound.

The line and the reminder read the coordinator's session alone: a subagent's prompt or Stop says nothing of a hold.

**Escape**: none, and none is needed. Instead: `make lane-release` where the hold is over; where it is still in use, end the turn again.

Owners: what a hold silences at the Stop, its line at a passing Stop, and `make lane-wait`'s wake at the same 1800 s
`COORDINATOR_KEPT_AWAKE`; the pause `POOL_TREES_KEPT_BUSY`.
