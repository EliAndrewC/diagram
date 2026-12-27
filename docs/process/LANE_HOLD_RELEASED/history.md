## A lane stopped for a landing by hand: forgotten, or named (2026-11-28, 461 T152)

- **Weighed**: a recorded hold said at a passing Stop, against one said at the prompt; the Stop held over any standing hold, against only one
  with hand-ins waiting past a bound.
- **Rejected**: the passing Stop: its plain output is not read by the model (461 T152's plan D10). Any standing hold: one nothing waits under
  delays no one's work (its D9).
- **Taken**: `named_at_prompt`, then at every prompt; `stale_bound` at `LANE_HOLD_STALE_S`, 1800 s, a GUESS sized from gate attempts of 0.3 to
  28.5 minutes (its D12), a Stop past it held each time until `LANE_HOLD_OK: <reason>` was written (its D8).
- **Reopens**: hand-ins found waiting under a hold that neither the prompt nor the Stop had named.

## The hold's line: every prompt, or once until it changes (2026-12-03, 468 T107)

- **Weighed**: the line at each prompt while the hold stands, against once until another hold stands or it is released.
- **Rejected**: each prompt: 22 such lines, 5,177 bytes, in the 17 hours from 2026-12-02 12:35Z, where saying it once leaves 3 lines and 757 bytes
  (468 T107's commit). The GM asked that the hook inefficiencies be prioritized; the task set that each
  hook message be said once until it changes (468 T107's line).
- **Taken**: `named_at_prompt` once a hold, keyed on its time, holder and reason, the compaction's exception with it (why.md).
- **Reopens**: a hold forgotten after its one line and before its reminder.

## The stale bound under a pool pause: read, or silent (2026-12-03, 468 T140)

- **Weighed**: a Stop held under a pause the GM had asked for, against the pool-idle guard silent while the run is stopped.
- **Rejected**: held: with the run stopped, each task newly filed blocked the coordinator's Stop once, about 10 forced turns (468 T140's line; those
  turns were the pool rule's, the hold rule silenced with it).
- **Taken**: `stale_bound` not read under `make pool-pause`.
- **Reopens**: hand-ins left waiting under a hold because a pause hid it.

## A stale hold: an escape each turn, or one reminder (2026-12-17, 477 T750)

- **Weighed**: the Stop held every turn past the bound until an escape is written, against held once a hold.
- **Rejected**: every turn: `LANE_HOLD_OK` was written 118 times from 2026-11-27 to 2026-12-12 (`make guard-log`'s counts, in
  `docs/process/COORDINATOR_KEPT_AWAKE/measurements/results/2026-12-12T14-52-43Z/counts.tsv`), each for a hold doing its job. The GM's words
  on a Stop hook that cannot tell a deliberate stop from a fault are in 477 T750's line.
- **Weighed**: the reminder as a printed line, against a Stop held once.
- **Rejected**: the printed line, for the same reason as 461 T152's passing Stop (477 T750's plan D7).
- **Taken**: `reminded_once`, the escape retired; `standing_bound` at `DELIBERATE_STOP_REMIND_S`, 7200 s, a GUESS, for a hold nothing waits under,
  standing under a pause (its plan D5, D6, D9).
- **Reopens**: `ident.json`'s trigger.

## One guard-table row, or a rule a behavior (2026-12-20, 495 T68)

- **Weighed**: the decision as 481 T09 and T16 moved it - a sentence, the pool-idle guard's whole table row and a row of `clone_sync_hooks.rs` -
  against a named rule for each behavior of the hold's line and its reminder.
- **Rejected**: the rows: the first is mostly the queue, the pick and the count, which are `POOL_TREES_KEPT_BUSY`'s, `BUILDER_SCHEDULING_POLICY`'s and
  `MEASURED_MAX_BUILDERS`'s, and still gave `LANE_HOLD_OK` as the escape 477 T750 retired; the second says nothing of a hold. Also rejected: the
  sentence's "every prompt", untrue since 468 T107.
- **Taken**: `named_at_prompt`, `stale_bound`, `standing_bound` and `reminded_once`; the label stays `CONVENTION`, the GM's words of 477 T750 being on the
  Stop hook and not on how a hold is said.
- **Measurements**:
  - 2026-12-20T07-40-48Z: 33 holds from 2026-11-29 to 2026-12-17, each released; 28 stood under 30 minutes, and 5 past it (50.3, 54.5, 162.4, 178.0 and
    303.0), 3 of those past two hours. No hold has stood since 477 T750, so `reminded_once` has not yet fired.
- **Reopens**: a behavior of the hold's line or its reminder found in the code that no card rule names.

## Where the code and the text disagreed at the close-out (495 T68, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `clone_sync_hooks.rs` (495 T74): same defect as `prompt`'s: `claimed` answers `l.coordinator()` for any session id in the develop branch layout. `prompt` in `clone_sync_hooks.rs` (495 T74): the hold line is gated on `agent_id` being empty alone, and `claimed` gives every session the coordinator's tree in the develop branch layout. `pool_idle_hooks.rs` (495 T75): same defect as `decide`'s. `decide` in `pool_idle_hooks.rs` (495 T75): the reminder is judged on `session.clone_dir()`, which by the file's own comment "answers the coordinator's tree from every tree, so it cannot tell the coordinator from another session".
- **Taken**: the text stands and the code is to follow, filed as 495 T74, 495 T75.
- **Rejected**: the text brought to the code: it would accept what the faults do: another session of the checkout is told at its prompt of a hold that is not its to lift; a second, non-coordinator session is told of the hold and given its release command; another session's Stop can use up the one reminder; another session's Stop under a due hold is held, and since the reminder is recorded once a hold for the whole checkout, the coordinator is then never held for it.
- **Reopens**: a hold left standing over hand-ins that only another session of the checkout was there to lift, the coordinator taking
  no turn.

## The hold's own effects on the lane named here (2026-12-20, 495 T69)

- **Weighed**: the hold's effects on the lane - no runner under it (461 T152), the release's start (461 T152), a hand landing's own
  hold and its lift after `make land-stop` (461 T160, T186), the wind-down's park (477 T751) and a file that does not parse read as
  a hold (461 T152) - which stood in code comments and `docs/process/audits/lane-hold.md` alone, found by 495 T68: named on this
  card, against an ident of their own, `LANE_STOPPED_BY_COMMAND` or `LANDING_ONLY_IN_LANE`.
- **Taken**: `runner_held`, `wind_down_parks`, `release_starts_runner`, `hand_landing_holds` and `unparsed_is_hold` on this card,
  its summary widened to say the hold stops the runner; the label stays `CONVENTION`, no ruling of the GM's being on these effects.
  Answers RN-045 with `hand_landing_holds`.
- **Rejected**: an ident of its own: the effects and the reminder are of one file and one pair of verbs, and the reminder exists
  because of what the hold stops. `LANE_STOPPED_BY_COMMAND`: its rule is the runner's stop command and a hand kill refused, where
  the hold ends no runner by its pid and every runner reads it. `LANDING_ONLY_IN_LANE`: its rule is where a landing runs, and a
  hand landing's hold is one effect of the hold among five.
- **Reopens**: the hold's effects on the lane and its reminder changed apart, by different tasks, twice in the last 50 landed
  tasks that changed either (a GUESS), which would make them two decisions.
