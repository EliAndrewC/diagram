## Each Stop guard's seconds kept (2026-12-09, 477 T258)

- **Weighed**: timing a guard by hand when a Stop is felt to be slow, or a row for each guard at every Stop.
- **Rejected**: by hand: `pool-idle-hooks` stood at 22 to 60 s a Stop, against 1.2 s for the other six together, until each was timed so.
- **Rejected**: an entry of the guard log's own kind for each: `make audit` would count it as a guard's firing.
- **Taken**: `guard_seconds_kept` for the two stop events, with one earlier file kept.
- **Reopens**: a file that lasts less than a day.

## The slow guards of every other event (2026-12-09, 477 T284)

- **Weighed**: rows for the stop events alone, for every guard of every event, or for the slow ones of the other events.
- **Rejected**: the stop events alone: a commit's 9 to 14 s lay in two guards that no row named.
- **Rejected**: every guard: some 60 on each tool call.
- **Taken**: `SLOW_SECS`, at one second.
- **Reopens**: a guard over a second that no row named.

## A slow hook is asked why (2026-12-09, 477 T288)

- **Weighed**: what a hook's whole time may be. The GM's words of 2026-12-09 are in 477's request.
- **Taken**: `other_hook_asked_why`, with no gate. The first asking cut a Stop on a transcript of 765 MB from 7.63 s to 1.34 s, by reading
  back from its end.
- **Reopens**: a ruling that sets a figure.

## One second for the Stop (2026-12-16, 477 T648)

- **Weighed**: the GM's figure for the total, and how it is held: on computing alone, on computing and waiting each, or on both together;
  and a notice at the end of a turn that passed it.
- **Rejected**: computing alone: a sleeping guard would pass. The Stop's one long wait then was 10 s for a starter of the lane's watchdog.
- **Rejected**: a second for each: two seconds would pass.
- **Rejected**: the notice: it would wake the coordinator's whole context.
- **Taken**: `stop_under_a_second`, `llm_check_apart` and the `(all)` row of `whole_time_kept`. The guards took 0.32 to 0.35 s after it.
- **Reopens**: a Stop check that asks an LLM, whose budget has then to be set.

## The test taken out of the ordinary runs (2026-12-17, 477 T711)

- **Weighed**: the guards' computing held in a truer world, a measurement the lane reports, or the test left out until one of them is built.
- **Rejected**: the test left where it was: it measured 4.656 s on a loaded machine, 3.000 of them computing, and stopped every promotion,
  while live Stops had a median of 0.46 s that night.
- **Taken**: the test ignored, and run by hand. The other two were left to a later task, 494 T20.
- **Reopens**: 494 T20.

## A prompt's whole time (2026-12-21, 501 T08)

- **Weighed**: a prompt's slow guards alone, as for the other events, or its total on every call.
- **Rejected**: the slow guards alone: they gave 189 rows and no number of prompts to set them against.
- **Taken**: `whole_time_kept` for a prompt.
- **Reopens**: another event whose usual time has to be known.

## An ident of its own (2026-12-25, 528 T30)

- **Weighed**: `GUARD_FIRINGS_LOGGED`, `HOOK_EVENTS_LOGGED`, `TARGET_TIME_RATCHETED`, `TIME_THE_GOAL_COUNT_THE_GATE`, or an ident of its own.
- **Rejected**: `GUARD_FIRINGS_LOGGED`: it records what a guard did, and most of these rows are of guards that did nothing.
- **Rejected**: `HOOK_EVENTS_LOGGED`: it is a feature's record of its events, and holds no guard's time.
- **Rejected**: `TARGET_TIME_RATCHETED`: its ceilings are of `make` targets, come from their own past times, and refuse.
- **Rejected**: `TIME_THE_GOAL_COUNT_THE_GATE`: it says how a speed change is judged, not how long anything may take.
- **Taken**: this ident, the rows among its rules, since the total is what the second is read against. No behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-07-26Z/` - 879 of 1,831 Stops at or past one second in 27.8 hours, the median 0.856 s, at a load
    average of 55; `escalation-hooks` had the most seconds of them. The two faults it shows are filed as 527 T69 and 527 T70.
- **Reopens**: a rule of how long a hook may take found in the code that this card does not hold.
