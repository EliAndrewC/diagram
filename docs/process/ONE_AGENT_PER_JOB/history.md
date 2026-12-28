## A batch's second review refused (2026-12-08, 477 T216)

- **Weighed**: one batch, lane-331, reviewed by the runner's agent and by the session's own, both replies recorded, the second over the
  first, after 870 s and 993 s of review: whether the dispatch of the second is refused, and on what sign.
- **Taken**: `one_tier_cycle_a_batch`, on the runner's agent living or the reply recorded. The task's line names both signs.
- **Reopens**: a batch's review or fix-up check recorded twice with no `TIER_CYCLE_OK`.

## A feature's second drafter refused (2026-12-09, 477 T295)

- **Weighed**: two drafters met in feature 483's directory, one backing off: what tells the session that the first still runs; how
  long an unmarked agent counts; and how much of a transcript is read for its feature.
- **Rejected**: the session's notices: the one it had repeated an old stop, and misled it.
- **Rejected**: a bound near 10 KB on the read: a longer prompt would be cut and its feature missed
  (`docs/process/audits/spec-cycle-one-a-feature.md`, which weighed no bound as well).
- **Taken**: `one_drafter_a_feature`, on the harness's mark, with `WINDOW_S` and `FIRST_LINE_MAX`, and a cycle's own `spec-amend` let through
  (T295-D4). An agent unmarked for good is real: 16 of the session's 6,238 agents were, counted
  2026-12-09 (477 T295's plan section, T295-D3).
- **Measurements**: 227 drafters' prompts were 665 to 9,872 bytes, so `FIRST_LINE_MAX` is 26 times the longest.
- **Reopens**: a prompt longer than `FIRST_LINE_MAX`; or two drafters on one feature with no `SPEC_CYCLE_OK`.

## A resume held as a dispatch is (2026-12-09, 477 T332)

- **Weighed**: a `SendMessage` to a finished drafter while another of its feature runs, which passed, the rule reading dispatches alone.
- **Taken**: `one_drafter_a_feature` reads a `SendMessage` too, with the same mark, window and escape.
- **Reopens**: as the entry above.

## An ident of its own (2026-12-25, 528 T16)

- **Weighed**: which decision owns the two refusals, until now recorded in their tasks alone, and whether they are one decision:
  `COORDINATOR_KEPT_AWAKE`, `COORDINATOR_ONLY_ORCHESTRATES`, `WHO_MAY_WRITE_WHERE`, `EXPENSIVE_RUN_NOT_REPEATED`, or an ident of their own.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: its `one_wake_up` refuses a second waiter because it would wake the session twice; no agent's
  work is doubled or overwritten.
- **Rejected**: `COORDINATOR_ONLY_ORCHESTRATES`: it says which work the session leaves to agents, not how many take one job.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: it keeps a drafter to its own feature's directory, where both of these drafters stand.
- **Rejected**: `EXPENSIVE_RUN_NOT_REPEATED`: it holds a gate run again by the session that ran it, after it ended.
- **Rejected**: an ident for each: they have one reason, and the second was built on the first's model.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-08-00Z/` - of 381 reviews and fix-up checks recorded, 2 recorded twice, neither of them
    among the 31 since `one_tier_cycle_a_batch`; 2 second drafters refused; 1 pair of 94 `spec-cycle` runs on one feature at once, on
    2026-12-23, while a fault since fixed (502 T36) made the guard take the coordinating session for a child session. The same dispatch
    replayed is refused.
- **Reopens**: a second agent found on another kind of job, as a close-out's, that no rule here holds.

## The program's cycle counts as a drafter (2026-12-28, S2616)

- **Weighed**: `one_drafter_a_feature` left to the agents alone until S2631 ends the `spec-cycle` agent, or reading the program's ask too.
- **Rejected**: leaving it: the session may use either way until then, and a drafter that `make spec-cycle` starts is no subagent of the session's,
  so the guard could not see it.
- **Taken**: a feature whose ask file stands refuses the session's drafter, and `make spec-cycle` refuses a second ask. Not covered: an
  agent already running when the program is asked.
- **Reopens**: a feature drafted by the agent and the program at once.
