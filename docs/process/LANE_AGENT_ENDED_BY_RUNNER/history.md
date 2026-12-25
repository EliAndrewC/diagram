## An agent that outlives its work (2026-12-06, 477 T05, 477 T12)

- **Weighed**: an agent left to end by itself, or ended by the runner; its work's end read from the record, or from the processes left
  under it; and no grace, or one.
- **Rejected**: its own end alone: the tier review of lane-224 lived 10 h 46 min and was killed by hand (477 T05).
- **Rejected**: a census of the processes, for the reason `done_work_ends_it` has in `why.md`; and no grace, a builder's report lost.
- **Rejected**: the record alone: an agent whose run ended with nothing recorded would never be ended, its batch waiting with it (477 T12).
  Its output file, written only as the run ends, shows it.
- **Taken**: `done_work_ends_it` and `term_then_kill`; `REAP_S` 900 s and `KILL_S` 60 s, each a GUESS.
- **Reopens**: an agent ended with its report unwritten or its output cut in the middle of a message.

## A builder cut off from its API (2026-12-14, 477 T515)

- **Weighed**: a silent builder left to the session, or ended and briefed again; a hand-in under it never cut, or cut at a bound.
- **Rejected**: left: in a network outage on 2026-12-14 three builders lived over 5 hours with no transcript written, and nothing said so.
- **Rejected**: a hand-in never cut: one hung on the same outage would hold its tree for good.
- **Taken**: `silent_ended` and `silent_work_briefed_again`; `SILENT_S` 600 s, `MAKING_S` 600 s, `HANDING_IN_S` 1,800 s and `RESTARTS` 2,
  each a GUESS.
- **Reopens**: a builder ended silent that was at work, more than 1 in 200 of the last 500 builders (GUESS); or one hung past an hour.

## A final message read as the end (2026-12-19, 494 T90)

- **Weighed**: the 900 s for every builder, or a shorter grace where its final message stands; and any process under it cut, or a hand-in
  spared.
- **Rejected**: the 900 s: 494 T83's builder and repair r644's each held a builder's place about 15 minutes past their last word.
- **Rejected**: any process cut, though the task's line says so: `why.md` has the reason a hand-in is spared.
- **Taken**: `final_message_is_its_end`; `FINAL_S` 30 s, a GUESS. Of 527 builder sessions since 2026-12-15 that ended on such a message
  520 were gone within 6 s and 7 were held 783 to 1,128 s; Stop hooks sent 15 back to work, the last after 10.1 s.
- **Reopens**: a builder ended within its grace that a Stop hook then had work for.

## An ident of its own (2026-12-25, 528 T24)

- **Weighed**: which decision owns these ends: `HEADLESS_SESSION_RESUMED`, `POOL_TREES_KEPT_BUSY`, `AGENT_STALL_REPORTED`,
  `STALLED_SESSION_MARKED`, or an ident of its own; and one for the finished and one for the silent, or both in one.
- **Rejected**: `HEADLESS_SESSION_RESUMED`: it takes a page session up again with its own context, while these are ended for good, the work
  going to a fresh builder; neither one's bound rests on the other's.
- **Rejected**: `POOL_TREES_KEPT_BUSY`, whose `why.md` told these ends in passing and whose card had none: it says who fills a free tree,
  and reviewers, which hold none, are ended too. What a report must say to be an end, and `CHECKING_S`, were weighed there (477 T509,
  497 T22) and that record stays there.
- **Rejected**: `AGENT_STALL_REPORTED` and `STALLED_SESSION_MARKED`: they tell a session or the GM of a stall and end nothing.
- **Rejected**: two idents: a finished builder is ended by the silent bound where nothing sooner reads its end, so each bound is weighed
  with the others.
- **Taken**: this ident, each rule as the code has it; no behavior changed. A withdrawn task's builder ended with no grace (477 T693) is in
  `done_work_ends_it`.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-27-00Z/` - of the 1,111 builders whose end was read since 2026-12-13, the runner ended 34: 22 past
    their report, 8 silent, 3 on their final message and 1 withdrawn. Of the 8 silent, 5 had closed their turn and so were finished, not
    hung.
- **Reopens**: a rule about the runner ending an agent found in the code that this card does not hold.
