## A batch ends on files no change holds (2026-12-01, 468 T11)

- **Weighed**: the runner stopping with the batch open, or the batch ending with the file and its owner named.
- **Rejected**: the stop: lane-63 and lane-67 stood 89 and about 60 minutes on files the session had filed, and nobody was told.
- **Taken**: `named_file_ends_batch` and, of `foreign_row_ejects_nothing`, the batch that names the file; a batch formed again on
  `develop`'s next snapshot.
- **Reopens**: a batch ended on a file that one of its own changes had broken.

## A file several changes grew is no one builder's (2026-12-10, 468 T284)

- **Weighed**: an over-size file that several changes hold sent back to each of them, as any row naming several changes is, its growth
  split among them, or the row read as naming none.
- **Rejected**: sending it to each: every builder would be handed the same growth of a shared file.
- **Rejected**: splitting the growth: a new rule that no measure supported (468 T284's plan section).
- **Taken**: `shared_growth_no_builders`.
- **Reopens**: a file's growth that is plainly one change's, held up because another change touched the file.

## A row naming no file waits on `develop` (2026-12-10, 477 T151, `ask:t151-hold-three-occurrences`)

- **Weighed**: each hand-in restarting the refused snapshot, or the batch waiting for a `develop` that answers the row.
- **Rejected**: the restarts: lane-292, lane-369 and lane-375 were each refused so and ended by hand, lane-369 after 8 attempts in about 100
  minutes with 19 changes held off main.
- **Rejected**: forming again without limit: the arbiter's ruling allowed it once for a batch, and then the session's own route.
- **Taken**: `no_file_waits_on_develop`.
- **Reopens**: a wait that no later `develop` could have answered.

## A stop with a row beside it ends once `develop` moves (2026-12-14, 477 T511, `ask:lane-465-stale`)

- **Weighed**: a hand `make lane-end` for each such stop, or the runner ending the batch itself.
- **Rejected**: the hand end: lane-444 lost 11.5 minutes to it, and lane-465 waited on the same step.
- **Taken**: `stale_snapshot_reforms`, once for a batch.
- **Reopens**: a batch ended on rows that the newer `develop` did not answer.

## It forms again as often as `develop` moves (2026-12-15, 477 T579, `ask:lane-511-stale`)

- **Weighed**: the once of the entry above kept, or dropped with `develop`'s own moves as the bound.
- **Rejected**: the once: lane-511, lane-510's changes formed again under it (`l7r-reports/477-T579.md` in the shared git directory), was
  refused 5 times on rows `develop` had answered, and its runner died 3 times in about an hour with nothing landed.
- **Taken**: `stale_snapshot_reforms` as it stands: a later end wakes the session, and a restart ends a stale stop without running it.
- **Reopens**: a run of ends in a row that the session was woken for and could have stopped.

## The next batch waits for the check to pass (2026-12-20, 494 T74)

- **Weighed**: a batch formed on any move of `develop`; an earlier check, at the filing or at promotion; the refusing check asked of each
  tip before a batch forms.
- **Rejected**: any move: lane-606 to lane-609 all ended on one filed line.
- **Rejected**: the earlier check: by the GM's ruling, which the task's line records, validation may be where a fault is first caught.
- **Taken**: `tip_asked_before_batch`, let go early for a row that names a waiting change.
- **Reopens**: a tip asked and passed whose batch then ends on the same check.

## Ended at once where `develop` is already past (2026-12-20, 497 T62)

- **Weighed**: a refused batch always waiting first, or ending at once where a newer `develop` is there already.
- **Rejected**: always waiting: lane-621, refused on faults its own recomposition made, which neither its snapshot nor `develop` held, landed
  nothing after 29.8 minutes.
- **Taken**: `stale_snapshot_reforms` before `no_file_waits_on_develop`, but for a batch formed again already, which still waits, as the
  arbiter ruled for 477 T151.
- **Reopens**: as for `no_file_waits_on_develop`.

## A whole batch red on others' content is not searched (2026-12-20, 497 T84, `ask:dead-size-rows-batch`)

- **Weighed**: bisecting the batch as for any red, running the check on `develop`'s tip, or reading the refusals against what the
  changes wrote; and that reading ending a batch formed again already, or not where it rests on a file's name alone.
- **Rejected**: bisecting: lane-625 ran 6 times in 61.3 minutes over two lines its snapshot already held, and landed nothing.
- **Rejected**: the run on `develop`'s tip: the harder route, by the comment opening `lane_batch/src/run/unowned/foreign.rs`, which gives
  no more.
- **Taken**: `whole_red_reforms`, with its limit on a batch formed again already, for why.md's reason. The task also ended a batch at a
  part's refusal within such a bisection; the lane has since stopped bisecting a red that names no unit, so no such part runs.
- **Reopens**: a batch ended so whose own change had turned the file red.

## A part refused on its own files is that part's red (2026-12-20, 499 T35)

- **Weighed**: a part of a bisection refused on a row naming no change stopping the runner, as before; every such row read as the part's
  red; or only a row that names a file.
- **Rejected**: the stop: lane-628 ran its refused first half at attempts 4, 6, 8, 11 and 13, and its other half never ran.
- **Rejected**: every such row: it would eject the changes one by one on a row that names no file, which says nothing of any part.
- **Taken**: the exception in `foreign_row_ejects_nothing`.
- **Reopens**: a change ejected by a search that such a row had sent on, where the change had not caused it.

## An ident of its own (2026-12-25, 528 T01)

- **Weighed**: `RECORD_CHECKS_OWED_BY_WORDS`, `EJECTED_COMMITS_ONE_REPAIR`, `EXPENSIVE_RUN_NOT_REPEATED`, or an ident of its own.
- **Rejected**: `RECORD_CHECKS_OWED_BY_WORDS`, which the code cited: it says what the record gate's row must name, not what becomes of the
  batch.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR`: it rules the repair of a change that was ejected, and these rules eject none.
- **Rejected**: `EXPENSIVE_RUN_NOT_REPEATED`: it holds a session's own repeated gate, and changing that would not reopen these.
- **Taken**: this ident, its rules as the code has them; no behavior changed. A killed runner's attempt ended from its log, found beside
  them, is not taken here: it is about a runner that died, not about whose the red is.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-08-14Z/` - of 633 snapshot batches since 2026-11-28, 108 ended or waited so, 722 minutes of
    batches in all, and no change was ejected after such an end. 12 in a row, lane-635 to lane-646, formed again on 2026-12-21 and -22.
  - `measurements/results/2026-12-25T09-33-34Z/` - of the last 200 landed changes, each one hand-in, 30 had stood in a batch that ended or
    waited so (15%); of all 1,709 since 2026-11-28, 219.
- **Reopens**: a change ejected for a row that names none, or more than 50 of the last 200 landed changes having stood in a batch ended or
  held by these rules (25%, a GUESS).

## A gate that never ran, and a stop after a green one (2026-11-29 to 2026-12-17, 464 T88, 468 T218, 477 T239, T664's repair r604 and T755; placed by S88)

- **Weighed**: such a refusal read as any red of the landing's, or told apart by its own words.
- **Rejected**: as any red: lane-348 was searched after a claims round ran out behind green gates, and a sound change named "a flaky red?"
  (477 T239); lane-569 halved 24 changes on four refusals of the disk floor and ejected one (477 T755).
- **Taken**: `unrun_gate_is_no_red` and `stop_after_green_is_no_red`.
- **Weighed**: which decision states them: this one, `RED_CHARGED_TO_ITS_CAUSE`, or `CLAIMS_REFUSAL_ROUTED_EARLY` for the claims round's.
- **Rejected**: `RED_CHARGED_TO_ITS_CAUSE`: it says whose a red is, and here there is none. `CLAIMS_REFUSAL_ROUTED_EARLY`: it says when the
  round stops a landing, not what becomes of the batch.
- **Taken**: this ident: the same rule, a stop that is no change's fault ejecting none, at another place.
- **Reopens**: a change ejected after a gate refused before it ran, or after a green one.

## A file only the batch's own commit wrote is said to be its (2026-12-28, S2020)

- **Weighed**: such a file said to be main's own or its feature's spec's, as before; the batch's own commit named as its owner; the same for
  a feature's whole directory, which the push's `closing` row names.
- **Rejected**: as before: a test of the lane's flow showed a file that a review-only commit alone had written called `main's own file`,
  though main had never held it.
- **Rejected**: the directory too: what a closing owes is no fault of the last commit to have written there.
- **Taken**: `named_file_ends_batch` as it stands, its `owed` line naming the batch's own commit by kind, sha and subject where no filing
  wrote the file.
- **Reopens**: an `owed` line of such an end naming as owner one that never wrote the file.

## Where a wait says its way out (2026-12-28, S954, `ask:t572-followups`)

- **Weighed**: the session's hold-and-ask given at the first tip that refuses the rows too, as before, or in the wait's first line.
- **Rejected**: at that tip: its line wakes no one now (`COORDINATOR_KEPT_AWAKE`, S954's entry), so nobody would read it.
- **Taken**: `no_file_waits_on_develop`, its first line naming the ruling to ask for and the `make lane-end` after it.
- **Reopens**: a batch left waiting because the session was not told again.
