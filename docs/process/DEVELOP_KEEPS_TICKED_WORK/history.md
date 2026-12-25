## A snapshot that reverts what `develop` holds is held (2026-12-13, 477 T481)

- **Weighed**: when an eject on `staging` has reverted work already promoted, whether promotion goes on, which would have taken
  the work of four tasks that one batch ejected off `develop`, or is refused until the work is back.
- **Weighed**: whether a reverted file that was edited since is compared whole or by the hand-in's own lines. The plan's review asked for
  the lines, first those added and then those removed (477 T481's plan section, its rounds 1 and 2).
- **Rejected**: comparing whole files alone: the review's two cases, an edit after the revert and a removal put back, both moved
  `develop` over the missing work.
- **Rejected**: answering such an eject as already built: that changes nothing on `staging`, so the revert stands.
- **Taken**: `standing_revert_holds_snapshot` and `edited_file_read_by_lines`.
- **Reopens**: work found missing from `develop` with its box ticked there, taken off by a commit that is no lane eject.

## A later repair cancels the eject (2026-12-15, 477 T551)

- **Weighed**: whether an eject whose task a later hand-in repaired still holds the snapshot, and where that repair is read from.
- **Rejected**: holding it: the repair of 486 T12 (r526, commit b9a5d2b6e2) had mended the code it put back (477 T551's plan section),
  and promotion stood still from 03:04Z to past 04:32Z with two questions to the round arbiter, whose remedy this is.
- **Rejected**: letting a repair that was itself ejected cancel: its own revert leaves the first one standing (477 T551's
  plan section).
- **Taken**: `later_repair_cancels`, read from the snapshot's own commits, as the ejects are.
- **Reopens**: a repair that cancelled an eject while leaving out work `develop` held.

## The held state is said once (2026-12-17, 477 T637)

- **Weighed**: a line to the session at every held snapshot, or one for each state.
- **Rejected**: every snapshot: the ten lines from check-2941 to check-2950, 32 minutes of 2026-12-16, said one thing (477 T637's plan
  section, counted in `lane.jsonl`; its task line names six of them).
- **Taken**: `said_once_a_state`. That the repair's progress is a count of its log lines was the builder's choice; the hour is the task's.
- **Reopens**: a held `develop` that the session did not act on because the line had gone quiet.

## An ident of its own (2026-12-25, 528 T20)

- **Weighed**: which decision owns the hold: `TASK_TICK_BRANCH`, `NO_KNOWN_REGRESSION_LANDS`, `EJECTED_COMMITS_ONE_REPAIR`, or an ident of
  its own.
- **Rejected**: `TASK_TICK_BRANCH`: it says where and when a box is ticked and unticked. This hold reads no box, and moving the tick would
  not change what it compares.
- **Rejected**: `NO_KNOWN_REGRESSION_LANDS`: it stops work after which something fails that passed before. This hold runs no test and
  asks for no failure: it compares files.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it says which builder mends ejected changes, not what may be promoted meanwhile.
- **Taken**: this ident, for what stood in the code alone; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-15-00Z/` - 46 of promotion's 4,125 runs were held so, all from 2026-12-13 to 2026-12-16, for 8
    ejects; none since the lane stopped reverting what `develop` holds (477 T644, committed 2026-12-16T22:00Z).
- **Reopens**: a hold in a later run, which means an eject still reaches promoted work.
