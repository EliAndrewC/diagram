## The hand-run look made automatic (2026-10-12, 383 request.md; 383 D10 to D13)

- **Weighed**: a session's hour looked at by hand from another session, or by every session of itself, and by whom.
- **Rejected**: going on by hand: the look had found many faults, and only the session watched got it.
- **Taken**: `hour_of_work`, `tick_held` and `ruling_restarts_hour`, on the glyph check's clock, the round arbiter as the reviewer
  (383 FR-008, FR-009, FR-011).
- **Reopens**: the GM's word.

## Due at a gate or a dispatch too (2026-10-13, the arbiter's ruling on `hour:374-match-the-research-continued@2`)

- **Weighed**: the hour asked at `make tick` alone, or at the next gate or dispatch as well.
- **Rejected**: `make tick` alone: one such hour ran 216 minutes, its batch ticking nothing until then.
- **Taken**: `opened_past_hour`, the round arbiter's own dispatch let through.
- **Reopens**: a step-back whose window is over twice the hour while the switch is on. Set here, no source giving a trigger.

## One message is one decision (2026-10-18, 385 T20, 385 D42)

- **Weighed**: each dispatch asked alone, or a message's dispatches together.
- **Rejected**: each alone: one message's five dispatches were split two and three.
- **Taken**: the 5 s window of `opened_past_hour`, never for a gate; the figure widens the batching hook's own window, a GUESS.
- **Reopens**: a message split again, or a second message let through by the window.

## Idle time is not work (2026-10-19, the arbiter's ruling on `hour:397-campaign-costs-arrows-paper-rents-plays@1`)

- **Weighed**: all time since the feature's claim, the waits for the GM aside; the time worked under the feature, read from its
  sessions, commands or commits; or all but the long gaps in the feature's event log.
- **Rejected**: all time since the claim: 397, claimed overnight, came due on its first touch with a window of 272 minutes, about
  260 of them other features' work.
- **Taken**: the long gaps left out, in `hour_of_work`. Why the gaps and not what the ruling named is unexplained.
- **Reopens**: a checkpoint due on a feature's first touch after an idle stretch.

## Suspended, not removed (2026-10-21, 405 amendment 4, 405 T43)

- **Weighed**: the step-back kept running, suspended or removed.
- **Rejected**: removing it: the GM asked that it stay.
- **Taken**: `switch_suspends`, set `off` the same day. The source gives his choice and no reason for it.
- **Reopens**: the GM's word to resume it or remove it.

## An ident of its own (2026-12-24, 522 T69)

- **Weighed**: which decision owns the checkpoint, recorded until now only in a guard-table row four idents had copied:
  `GLYPH_CHECK_HOURLY`, `ROUND_ARBITER_RULES_AT_TRIPWIRE`, or an ident of its own.
- **Rejected**: `GLYPH_CHECK_HOURLY`, which held it for want of an owner: that decision says when one check may be dispatched, and goes
  on unchanged while this one is suspended.
- **Rejected**: `ROUND_ARBITER_RULES_AT_TRIPWIRE`: its rulings follow something gone wrong, where this one follows the clock alone, and
  the GM suspended this one while those stand.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T14-00-02Z/` - 77 hours ruled from 2026-10-13 to 2026-10-21, 5 of them `change-route`, and none
    since the switch went off; 2 dispatches or gates refused on 2026-12-08, the day the switch's file was moved.
- **Reopens**: a checkpoint rule found in the code that this card does not hold.

## The switch's reason held to the floor of every escape (2026-12-26, S29)

- **Weighed**: `switch_suspends`'s own floor of two words, against `GUARD_ESCAPE_STATES_REASON.reason_floor`.
- **Taken**: `reason_floor`: the switch lifts every rule here for every session, and no source gives a basis for asking less.
- **Reopens**: a true reason to throw the switch refused for want of eight characters, once.

## The owed reviews asked of the project by its own command (2026-12-28, F532.T09)

- **Weighed**: a first attempt at this rule's tie to the maps: `tick_held` read the owed reviews by a call into the code that knows maps and sheets, so the checkpoint could not leave with the tooling.
- **Taken**: `tick_held` as it stands, asked by the command that `reviews-owed` in `.settings/project.toml` names. A command that fails is said, with the switch that lifts the hold, and an hour is not
  opened on it. The hour (`HOUR_S`) and the state, now in `feature-clock.json`, move with the checkpoint, no figure changed.
- **Rejected**: the reviews handed in by each caller: the tick, the arbiter and the step-back's bundle are the tooling's too, so each would hold the tie instead.
- **Reopens**: the step-back turned on and the command found too slow for `make tick`.
