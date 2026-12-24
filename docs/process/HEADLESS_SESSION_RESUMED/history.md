## A quiet headless session is resumed by its runner (2026-09-30, 295 item 3, 295 T03)

- **Weighed**: how a headless session waiting on its own background agents gets going again (295 research R3).
- **Rejected**: the runner's wait on the process alone, as it stood: a check session whose five re-checks returned within three minutes
  sat about two and a half hours.
- **Taken**: `stall_resumed` and `resumes_capped`, a watch beside each session, using the resume the runner already had for the usage
  limit without its wait. The reasons are in why.md.
- **Reopens**: a session ended while a tool call of its own was still running; or a session given up at the cap that a later run
  finished.

## The reports handed over, and an earlier resume (2026-10-03, 317 research, commit fa30940d5c)

- **Weighed**: what a resumed session is told of its agents, and how long it waits once they are back.
- **Rejected**: a resume with the bare words to continue: a check session of 317 whose eight checks had all returned within two minutes
  of its turn's end dispatched all eight again.
- **Rejected**: the 15 minutes for every session: that one waited them out with its reports already queued.
- **Taken**: `reports_handed` and `returned_resumed_early`; and a session taken up by hand that stalls is resumed again, where it would
  have failed on an argument its command no longer carries.
- **Reopens**: a resumed session that dispatches again a check whose report it was handed.

## The card's rules (2026-12-24, 522 T61)

- **Weighed**: keeping the whole guard-table row this ident held, or the page-session runner's part alone.
- **Rejected**: the whole row: its finished-run part is `FINISHED_RUN_REPORTED`'s, its review-round part `LATER_ROUND_READS_DIFF`'s and
  its no-poll part `NO_POLLING`'s and `WAIT_BOUNDED_BY_PRODUCER`'s.
- **Rejected**: stating the watch given up on an unknown transcript as a limit of `stall_resumed`: it came over from a crash of the
  Python runner's thread in the port (449 T137), and no ruling chose it. It is a fault, filed as 523 T12.
- **Taken**: the four rules of the card, each as it was decided. The runner's retry of a failed session was never in this decision;
  523 T13 is filed to name its owner.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T09-03-21Z/` - 19 resumes of 15 sessions among 409 started, 16 of them early; four the most for one
    session, none at the cap, and all 15 ended without an error.
- **Reopens**: a rule of the old row that neither this card nor one of the idents above holds.

## Where the code and the text disagreed at the close-out (522 T61, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `watch.rs` (523 T12): `None => return (false, 0)` in `watch` ends the watch at the first check past 5 quiet minutes when the last assistant entry's `message` is of no known form, so that session is never ended at 15.
- **Taken**: the text stands, decided before the conversion ("ends and resumes a headless session silent 15 minutes with its process alive"), and the code is to follow, filed as 523 T12.
- **Rejected**: the text brought to the code: a session silent 15 minutes whose transcript has no known form would never be ended (523 T12; found by reading, no such transcript seen).
- **Reopens**: a session whose last assistant entry has a form the runner cannot read is ended at 15 quiet minutes while still at work, and loses that work (523 T12).

## The resume of a failed session placed here (2026-12-24, 523 T13)

- **Weighed**: which decision owns the runner's resume of a failed session, by the placement checklist: this one,
  `FINISHED_RUN_REPORTED`, `WAIT_BOUNDED_BY_PRODUCER`, `NO_POLLING`, `STALLED_SESSION_MARKED`, `AGENT_STALL_REPORTED`, or an ident of
  its own. No rule's behavior changed.
- **Taken**: this one, as `failure_resumed` and `far_reset_stops`. Its rule is the same, a headless session stopped short is taken up
  again with its own context, and the two are weighed together: the quiet's resume was built from the failure's (295 T03).
- **Rejected**: `FINISHED_RUN_REPORTED` (how a run's end reaches its caller), `WAIT_BOUNDED_BY_PRODUCER` and `NO_POLLING` (how a caller
  waits), `STALLED_SESSION_MARKED` and `AGENT_STALL_REPORTED` (stalls outside the runner): none says what the runner does with a
  failed session, and changing the wait after a failure weighs none of them again.
- **Rejected**: an ident of its own: every change to how a session is resumed would weigh both.
- **Rejected**: (commit f8526265d7, 2026-09-27) passing a failed session over for the next brief, which fails the same way.
- **Rejected**: (commit b078a937cb, 2026-09-29) one sleep as long as the wait computed: two queues sat idle 88 minutes after a
  limit was reset early. The sleeps were cut to 15 minutes, and the resumes raised from 14 to 44 to keep the reach near 11 hours.
- **Rejected**: (474 T03) resuming through the weekly limit: on 2026-11-24 a session that could not run for about 46 hours was
  retried, and its waiting builder and the stall check read it as live work.
- **Measurements**: the failures the runner's logs hold.
  - `measurements/results/2026-12-24T15-45-56Z/` - 3 of 426 sessions started were resumed after a failure, once each: one ended without
    an error, one was still in its 15-minute wait, and one's log stops at its wait, on 2026-11-24's weekly limit (474 T03). No queue
    has stopped at a far reset.
- **Reopens**: a session given up after its 44th resume that a later run finished; or a queue stopped at a reset that came inside 6
  hours.
