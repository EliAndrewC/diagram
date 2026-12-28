A review or a feature's drafting that one agent has in hand is not given to a second

**Refused** at the dispatch by `rust/guard/builders/src/guards/pool_idle_hooks.rs`:

- `one_tier_cycle_a_batch`: a `tier-cycle` dispatch, the session's or a subagent's, whose prompt names a batch (`BATCH=`) whose review
  or fix-up check the lane runner's own agent is running, or whose reply is recorded. Which of the two is read from the prompt's
  `BUNDLE=`, else from the batch's last owed line. Passed: an agent that ended with no reply recorded; a line the runner did not take.
  Instead: dispatch none; where the runner's agent ends with no reply, the lane wakes the session.
- `one_drafter_a_feature`: the session's `spec-cycle` or `spec-amend` on a feature, dispatched or resumed by a `SendMessage` to its agent
  id, while another of the session's drafts that feature, or a cycle asked by `make spec-cycle` stands on it (its ask's file). One runs
  where the harness has not marked it finished and its transcript moved within `WINDOW_S` (3,600 s, a GUESS). The feature is the one its
  first prompt names, read to `FIRST_LINE_MAX` (262,144 bytes, a GUESS over a longest prompt of 9,872). Passed: a subagent's own dispatch; a
  prompt naming no feature. Instead: wait for the program's line, or for the running one's notice that it finished; a notice that repeats an
  earlier stop is not that.

**Escapes**, a line of the prompt or the message, its reason as `GUARD_ESCAPE_STATES_REASON.reason_floor` asks (a shorter one is refused), recorded
(`make guard-log GUARD=pool-idle`): `TIER_CYCLE_OK: <why>` for the first, where the runner's agent is stuck; `SPEC_CYCLE_OK: <why>` for the
second, where the other was stopped by hand.

Neither rule holds a session the lane's runner or another session started.
