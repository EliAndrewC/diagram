A feature started is worked to its landing without stopping to ask

- `run_to_landing`: once the GM has started a feature, the session works through its tasks until the work is on `main`. It ends no turn
  on a question about how to go on.
- `blocked_part_passed`: where one part is blocked, the parts that are not are worked meanwhile.
- `stop_on_evidence`: a session stops only on evidence that no approach is likely to do the thing. Hard, slow, or several ways to do it is
  no such evidence; the next step when stuck is a measurement.
- `costly_guess_asked`: one question may come first: what is wanted, where a wrong guess would throw away an hour or more of work.

**Refused**:

- `set_down_held`: `make set-down` while the week's usage is under the weekly soft cap and the round arbiter has given no ruling on
  setting the feature down since its last task was started. Instead: go on, or `make arbiter-ask`. It passes where
  only parked stages are left or the week's figure cannot be read; an armed goal's cap stands in the soft cap's place.
  An account whose soft cap is switched off is under it at any figure.

**Escape**, for `set_down_held` alone: `SET_DOWN_OK="<reason>"` on `make set-down`, the reason as
`GUARD_ESCAPE_STATES_REASON.reason_floor` asks, logged, for a stop the GM asks for.
