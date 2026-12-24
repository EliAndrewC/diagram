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
