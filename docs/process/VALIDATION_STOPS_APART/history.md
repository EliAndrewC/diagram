## A switch for validation alone (2026-12-17, 489 T08; the GM's words in 489 request.md, "validation off, promotion and builders on")

- **Weighed**: how to stop validation while builders and promotion go on: a hold of the lane, or a switch of its own.
- **Rejected**: a hold: the lane's runner also started the run list's builders, so they would have stopped with it.
- **Taken**: the knob `validation`, with `landing_tier_stopped`, `batch_parked`, `rest_goes_on`, `no_stall_said` and `switch_said`, for
  the need why.md opens on.
- **Reopens**: the GM's word; or a batch formed, or a builder or a promotion held back, while the switch is off.

## The wait for the lane reads it too (2026-12-17, 489 T23)

- **Weighed**: whether the wait for the lane says a parked batch's silence, as it says any other batch's.
- **Rejected**: saying it: lane-571, parked by the switch, woke the session as a stall within the hour.
- **Taken**: `no_stall_said` in the wait as well, for a batch silent and for one awaiting its fix-up. The gap this leaves for an attempt
  still running is filed as 489 T25.
- **Reopens**: a wake over a parked batch.

## An ident of its own (2026-12-25, 528 T33)

- **Weighed**: which decision owns the switch: `LANE_HOLD_RELEASED`, `COORDINATOR_KEPT_AWAKE`, or an ident of its own.
- **Rejected**: `LANE_HOLD_RELEASED`: a hold ends the runner and must not be left standing, where this is a setting that may stand for
  days with the runner up; changing one asks nothing of the other.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it owns what wakes the session, and only `no_stall_said` touches that.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - the one time it was off, 5 h 7 min on 2026-12-17: no batch line, 13 promotions, 18
    builders briefed, and lane-571 resumed 89 s after the switch came on.
- **Reopens**: a rule of the switch found in the code that this card does not hold.

## The default named a rule (2026-12-25, S65)

- **Weighed**: the switch read as `on` where its record gives nothing or cannot be read, left as a remark, or named as a rule.
- **Rejected**: a remark: the code decides by it, and a test holds it.
- **Taken**: `on_by_default`; no behavior changed.
- **Reopens**: a batch formed while the switch was meant to be off, its record unread.

## 2026-12-27: `validation` leaves the settings file, where it stood at its default (503 T70)

- **Weighed**: an entry kept there that says what the code does without it, or its reason kept in a record.
- **Taken**: the record: who set `on`, when and why are in `F503/rulings-2026-12-27.md`. No rule's behavior changed.
- **Reopens**: the setting moved off its default, which puts an entry with its own reason in the file.
