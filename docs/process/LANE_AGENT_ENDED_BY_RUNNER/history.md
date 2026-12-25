## An agent that outlives its work (2026-12-06, 477 T05, 477 T12)

- **Weighed**: an agent left to end by itself, or ended by the runner; its work's end read from the record, or from the processes left
  under it; no grace, or one; and a fix-up builder's work over with its batch, or once its hand-in is answered (477 T11).
- **Rejected**: its own end alone: the tier review of lane-224 lived 10 h 46 min and was killed by hand (477 T05).
- **Rejected**: a census of the processes: a hook's waiter cannot be told from a builder's own `make` by its command line (commit e6de040d27).
- **Rejected**: no grace: a builder writes its report and final message after its hand-in (commit e6de040d27; 477 T05 asks for a grace and gives
  no reason).
- **Rejected**: the batch's end alone for a fix-up builder: a hand-in made after it is still taken, and one still at work would be ended
  and its commit lost (477 T11).
- **Rejected**: the record alone: an agent whose run ended with nothing recorded would never be ended, its batch waiting with it (477 T12).
  Its output file, written only as the run ends, shows it.
- **Taken**: `done_work_ends_it` and `term_then_kill`; `REAP_S` 900 s and `KILL_S` 60 s, each a GUESS.
- **Reopens**: an agent ended with its report unwritten or its output cut in the middle of a message.

## A builder cut off from its API (2026-12-14, 477 T515)

- **Weighed**: a silent builder left to the session, or ended and briefed again; a hand-in under it never cut, or cut at a bound.
- **Rejected**: left: in a network outage on 2026-12-14 three builders lived over 5 hours with no transcript written, and nothing said so.
- **Rejected**: a hand-in never cut: one hung on the same outage would hold its tree for good. The task's line does not mention it: its plan
  review blocked on it (477 T515's plan section).
- **Taken**: `silent_ended` and `silent_work_briefed_again`; `SILENT_S` 600 s, the task's "agent-stall's 600 s", `MAKING_S` 600 s,
  `HANDING_IN_S` 1,800 s and `RESTARTS` 2, each a GUESS.
- **Reopens**: a builder ended silent that was at work, more than 1 in 200 of the last 500 builders (GUESS); or one hung past an hour.

## A withdrawn task's builder: the grace, or none (2026-12-17, 477 T693)

- **Weighed**: the 900 s after its report kept for a run-list builder whose task was withdrawn, or none.
- **Rejected**: the 900 s: 477 T687 was withdrawn at 03:45 and its builder lived until its end at 04:00:50, while the handout picked its
  tree again four times.
- **Taken**: none, in `done_work_ends_it`, from the moment the report is written. The task's line asks for more, "a withdrawal reaps its
  builder at once"; its plan section says nothing of a builder with no report.
- **Reopens**: a withdrawn task's builder ended with work of its own still to write; or one with no report that held its tree.

## A final message read as the end (2026-12-19, 494 T90)

- **Weighed**: the 900 s for every builder, or a shorter grace where its final message stands; and any process under it cut, or a hand-in
  spared.
- **Rejected**: the 900 s: 494 T83's builder and repair r644's each held a builder's place about 15 minutes past their last word.
  The task's line left the first's cause open; its plan section measured it and found the two the same.
- **Rejected**: any process cut, though the task's line says so: `why.md` has the reason a hand-in is spared.
- **Taken**: `final_message_is_its_end`; `FINAL_S` 30 s, a GUESS. Of 527 builder sessions since 2026-12-15 that ended on such a message
  520 were gone within 6 s and 7 were held 783 to 1,128 s; Stop hooks sent 15 back to work, the last after 10.1 s.
- **Reopens**: a builder ended within its grace that a Stop hook then had work for.

## A report on file that is a draft (2026-12-19, 497 T22)

- **Weighed**: any report on file taken as the end, or only one that says its builder stops; and a live `make` of the builder's own not
  asked about, or holding the end for good, or up to a bound.
- **Rejected**: any report: 497 T07's builder was ended twice on 2026-12-19 in the middle of its checks, each report saying that they were
  open, and each time a new builder began the same checks again.
- **Rejected**: a `make` that holds the end for good: a hung check would hold the tree, and the next builder's same command would wait on it.
- **Taken**: `own_make_holds_end`, and the draft that ends nothing in `done_work_ends_it`. `CHECKING_S` is 5,400 s, a GUESS, counted from
  the `make`'s start, since a builder may ask a second check long after its draft.
- **Reopens**: a builder ended with a draft on file and its check inside the bound.

## An ident of its own (2026-12-25, 528 T24)

- **Weighed**: which decision owns these ends: `HEADLESS_SESSION_RESUMED`, `POOL_TREES_KEPT_BUSY`, `AGENT_STALL_REPORTED`,
  `STALLED_SESSION_MARKED`, or an ident of its own; and one for the finished and one for the silent, or both in one.
- **Rejected**: `HEADLESS_SESSION_RESUMED`: it takes a page session up again with its own context, while these are ended for good, the work
  going to a fresh builder; neither one's bound rests on the other's.
- **Rejected**: `POOL_TREES_KEPT_BUSY`, whose `why.md` told these ends in passing and whose card had none: it says who fills a free tree,
  and reviewers, which hold none, are ended too.
- **Rejected**: `AGENT_STALL_REPORTED` and `STALLED_SESSION_MARKED`: they tell a session or the GM of a stall and end nothing.
- **Rejected**: two idents: a finished builder is ended by the silent bound where nothing sooner reads its end, so each bound is weighed
  with the others.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-27-00Z/` - of the 1,111 builders whose end was read since 2026-12-13, the runner ended 34: 22 past
    their report, 8 silent, 3 on their final message and 1 withdrawn. Of the 8 silent, 5 had closed their turn and so were finished, not
    hung.
- **Reopens**: a rule about the runner ending an agent found in the code that this card does not hold.
