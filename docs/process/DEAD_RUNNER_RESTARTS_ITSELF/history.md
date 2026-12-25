## A killed promotion runner (2026-12-02, 470 T39)

- **Weighed**: the runner left until the next hand-in, or started by validation's runner once memory allows.
- **Rejected**: the next hand-in: the memory guard had killed the runner, and it came back only when one arrived.
- **Taken**: the kill's half of `unsupervised_promotion_restarted`, then the only restart there was.
- **Reopens**: a restart killed for memory in its turn.

## One stopped on an error (2026-12-12, 477 T433)

- **Weighed**: an error's stop left standing, started again as fast as a kill, or after a longer wait.
- **Rejected**: left standing: promotion stopped so four times on 2026-12-12, and only a hand-in, a filing or the session brought it
  back (477 T433's plan section, read there from the lane's log).
- **Rejected**: as fast as a kill: an error every step meets would cost a start at each look (the comment on `ERROR_WAIT_S` in
  `revive.rs`).
- **Taken**: the error's half of `unsupervised_promotion_restarted`, 120 s, a GUESS.
- **Reopens**: restarts after one same error, over the last 50 landed tasks, reach 5 of them (10%, a GUESS). The lane's log names no
  task, so each restart in their span is taken as a task of its own, a bound from above.

## A supervisor for each runner (2026-12-13, 486 D9, 486 T12)

- **Weighed**: the two runners restarting each other, or a parent process for each; a restart without end, or a cap; and the older
  restart by validation's runner (470 T39, 477 T433) acting on every death of promotion's, or only on one that no live supervisor
  watches.
- **Rejected**: each other: one may have stopped by design when the other dies with work waiting.
- **Rejected**: without end: a runner that dies on every start would be restarted forever.
- **Rejected**: the older restart on every death: one made beside a live supervisor would not count toward the cap (486 T12's plan
  section).
- **Taken**: `restarted_with_work_waiting`, `designed_end_stands` and `restarts_capped`. The GM approved the restart as one of the
  crucial fixes (486 request.md); the cap and its figures are the spec's own choice. `unsupervised_promotion_restarted` was narrowed
  to a runner that no supervisor watches, and does nothing after a `gave-up`. D9 leaves a runner whose supervisor was killed to the
  next hand-in or `make lane-start`; for promotion's runner alone the older restart goes past that exception.
- **Reopens**: a runner found dead with work waiting and no `restart` or `gave-up` line after it.

## An attempt left by a killed runner (2026-12-16, 477 T646, ask:lane-551-dead-attempt)

- **Weighed**: the attempt ended by hand, its gate run again, or its end read from its own log.
- **Rejected**: by hand: batch lane-551's gate ended red 29 minutes after its runner was killed, and the batch stood 25 minutes more, to a
  `make lane-end`.
- **Rejected**: the gate run again, which the task's line allowed too: it costs a gate's minutes for reds the log already holds (477
  T646's plan section).
- **Taken**: `left_attempt_ended_from_its_log`.
- **Reopens**: a batch that stands on a killed runner's attempt after its gate's end, with a runner alive.

## A batch already refused (2026-12-21, 499 T47)

- **Weighed**: any open batch read as work, or one stopped for repeated reds left out.
- **Rejected**: any open batch: on 2026-12-20 batch lane-628 took validation's runner through 3 restarts to 4 `gave-up` lines (499
  T47's plan section, read there from the lane's log).
- **Taken**: `refused_batch_is_no_work`.
- **Reopens**: a batch left out so that a restart would have landed.

## The builders as promotion's work (2026-12-23, 511 T23)

- **Weighed**: promotion's runner restarted for changes on `staging` alone, or for the builders it starts too.
- **Rejected**: changes alone: every free tree would wait on that runner while it is dead (the comment on `check_work` in
  `supervise.rs`).
- **Taken**: the builders' part of `restarted_with_work_waiting`.
- **Reopens**: the builders started by another process.

## An ident of its own (2026-12-25, 528 T18)

- **Weighed**: which decision owns the restart, which cited none: `COORDINATOR_KEPT_AWAKE`, `LANE_STOPPED_BY_COMMAND`,
  `LANE_HOLD_RELEASED`, or an ident of its own.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it says what wakes the session, the `gave-up` line among it; the restart is what makes
  waking it needless, and a change to either leaves the other as it is.
- **Rejected**: `LANE_STOPPED_BY_COMMAND` and `LANE_HOLD_RELEASED`: how a runner is stopped or held on purpose. This card only reads
  that it was.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-05-57Z/` - 43 restarts by the supervisors since 2026-12-15, 25 of promotion's runner and 18 of validation's: 7
    after a kill and 36 after an error, those a median 32 s from the `stop` line, the longest 86; 7 `gave-up` lines, all validation's,
    on two days; one restart by validation's runner, on 2026-12-13.
- **Reopens**: a rule about a dead runner found in the code that this card does not hold.

## The home of the left attempt's rule (2026-12-25, 528 T95)

- **Weighed**: `FOREIGN_RED_EJECTS_NOTHING`, beside whose rules the finding was read, or this ident.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it says whose a red is, and this rule is about a runner that died.
- **Taken**: this ident, the rule as the code has it; no behavior changed.
- **Reopens**: an attempt ended from its log for a cause other than a dead runner.
