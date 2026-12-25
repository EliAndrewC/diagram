Validation of `develop` for `main` is switched off on its own, while builders start and promotion to `develop` goes on

The switch is the knob `validation`, `on` or `off`.

- `on_by_default`: it is `on` where the record gives no setting or cannot be read.
- `landing_tier_stopped`: at `off` the lane's runner forms no batch, starts no gate attempt, and starts no fix-up, tier review or repair
  of a batch. `main` moves only by a gate attempt already running (`batch_parked`).
- `batch_parked`: a batch open when the switch goes off is left as it stands, its lines untouched, but an attempt already running goes to
  its end, and lands on `main` if it passes. Once the switch is `on`, the runner resumes the batch at its next look, or at its start.
- `rest_goes_on`: the lane's runner stays up, the run list's builders are still started, and promotion of `staging` to `develop` goes on.
- `no_stall_said`: what wakes the session or holds its turn takes neither a parked batch nor a `main` that does not move for a stall. A
  hand-in then holds the session's turn only until `develop` holds it.
- `switch_said`: `make lane` opens with one line giving the switch, how long it has been off, who set it and why, the batch it parks,
  what goes on, and the command that turns it on. At `on` it prints no such line.

Off: `make tiers SET=validation=off REASON="<why>"`; on again: `make tiers SET=validation=on REASON="<why>"`. Nothing is refused, so
there is no escape. A hold, which ends the runner, is `LANE_HOLD_RELEASED`.
