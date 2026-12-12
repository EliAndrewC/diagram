A coordinating session that ends its turn is woken only by something it left running or by the GM's next message. Whatever it
owes then waits on the GM noticing, for as long as the GM is away. So an end of turn with work owed leaves a wake source behind,
and each rule here is either one or a check that one runs. No one layer sees every case: the lane's wait knows the lane alone,
a Stop rule judges only at the end of a turn and only what it was written for, and a promise in words is read by no code.

- **`lane_wait_running`: the lane's own lines are the wake the session can count on.** The runner lands, ejects and asks for
  repairs without the session, and owes it a line for each; the wait turns those lines into one notification and has no ceiling
  of its own, so it wakes for nothing else. Starting it is the tooling's step, not a remembered one: the Stop names it while
  the lane holds work. A batch whose gate hangs writes nothing, so the wait writes the stall's line itself, and the Stop holds
  over a still `origin/main` with work on the lane. Its limit: with no batch open, no hand-in waiting and no stall it says
  nothing, which is `unwoken_stop`'s case; an owed review dispatch is `owed_dispatch_stop`'s. Do instead: start
  `make lane-wait` with `run_in_background: true`. `LANE_WAIT_OK` is for a wake the hook cannot see; over a stall it passes only
  a stop the GM asked for or the soft cap's set-down, since a runner that has written nothing for the heartbeat's length will
  not write the line a claim that it will wake the session counts on.
- **`unwoken_stop`: an owed item waiting on an event is never due, yet the session must act when the event comes.** So every
  open item counts, due or not, and the wait is what wakes the session at the lane's lines and at a dated item's time. Any
  agent or background task of the session's own counts as a wake source for this rule alone, since its case is the session's
  own wake, which any notice gives; the lane rule keeps the wait alone, its lines coming through nothing else. A scheduled
  wakeup is not read: `WAKEUP_ONLY_FOR_LIVE_LOOP` refuses one outside a live `/loop`, and reading cron calls would cost a
  transcript reading of its own; `LANE_WAIT_OK: <why>` is for such a wake, and for the GM's own message promised. Do instead:
  start `make lane-wait` with `run_in_background: true`.
  - Its limit, and the pause's: the pool's pause stops handouts, not the duty to stay woken. While it silenced this rule with
    the lane rule, no Stop under the soft cap's pause reached it (all 78 from 2026-12-12T05:13Z to 14:46Z, measurements/). A
    session the GM stopped with nothing owed is not held; one he stopped with work standing passes by `LANE_WAIT_OK` naming
    his stop, recorded.
- **`owed_dispatch_stop`: a line the wait already delivered wakes nothing again.** When the lane owes a tier review or a
  fix-up check, its `owed` line has woken the session once; a wait still running will not repeat it, and the batch's critical
  path waits on the dispatch. So the Stop is held whatever wait runs, until this session's transcript or the event logs hold a
  dispatch of the bundle. `LANE_WAIT_OK` passes it only for a stop the GM asked for or the soft cap's set-down, the two cases
  in which the batch is meant to wait. Do instead: dispatch the review the `owed` line names. Its limit: a dispatch is read by
  its bundle's path, so one made under another name is not seen.
- **`wait_for_conditions`: a promise read later fails where its condition already held when it was made.** The owed list's
  conditions are words no code checks, so the session waits for an event that has passed. A waiter checking at its start
  turns that into an immediate wake, and checking until the condition holds wakes the session the moment it does. Its limit:
  the conditions it can read - a task line on `develop`, a hand-in landed, a ref at a commit, a batch landed; any other promise
  stays the owed list's and `unwoken_stop`'s. The code is still to come, so nothing yet enforces it.
- **`watchdog_idle_wake`: a session stopped past every Stop rule is seen by nothing until the GM.** The watchdog asks the same
  conditions on a clock, after the turn has ended. It wakes only when a condition holds and the session has been inactive,
  since a turn re-reads the session's whole context: a wake every check is a turn a minute, and a wake for work the session has
  already begun is a turn spent on nothing. Each wake is judged correct when the session acted on it within minutes; the share
  says whether its conditions and knobs fit. A session rightly idle stops it with a recorded reason, so a stop is a decision,
  not a silence. The code and both knobs are still to come; until then nothing enforces it.
