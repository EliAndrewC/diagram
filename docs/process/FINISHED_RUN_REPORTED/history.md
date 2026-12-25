## A missed end of a run: a report, or a refusal (2026-08-30, 170 T07)

- **Weighed**: a report against a turn refused, for a session that had called a gate waiting four hours after it failed (170
  FR-004). The GM relayed the case and asked that the tooling prevent it (170's `request.md`).
- **Rejected**: the refusal: 170's table of decisions gives the fault as a session not knowing, which a block does not mend.
- **Taken**: `told_once` and `report_only`, for the reasons why.md gives.
- **Reopens**: a session that reports a finished run as still going although it was told of the run.
- **Measurements**:
  - `measurements/results/2026-12-24T06-52-05Z/` - the guard log of 2026-11-23 to 2026-12-24: 503 reports, 59 of a failed run,
    all of `make done`, the last on 2026-12-08; 2 of them fell within 2 s before a refusal of the same session's turn.

## Where the mark is kept: joined onto the tree, or the tree's own git directory (2026-11-27, 451 T441)

- **Weighed**: the mark joined onto the tree's `.git`, or one file for all trees, against the tree's own git directory.
- **Rejected**: the join: a linked worktree's `.git` is a file, so the mark was never written and the run was said at every Stop.
- **Rejected**: one file, against `own_tree_run`'s reason in why.md. Of the live-run mark, kept per tree with it, 451 T441's plan
  section adds that one shared file would let a Stop from one tree clear or overwrite the other's, and the reminder would
  repeat whenever the session's directory moved between them
  (`specs/451-time-retro-and-efficiency/archive/plan-done/049-T437-T464.md`).
- **Taken**: the tree's own git directory, in `own_tree_run`.
- **Reopens**: a run said again to a session already told of it.

## Which run is the tree's: the store's newest, or the one its gate named (2026-11-28, 462 T598)

- **Weighed**: falling back to the shared store's newest record where a tree names no run, against the tree written into each
  record and filtered on, against no fallback.
- **Rejected**: the fallback: since 462 T595 a fresh tree could be told of another's run.
- **Rejected**: the fallback dropped in linked worktrees alone: the coordinating session's own tree named no run either.
- **Rejected**: the tree in each record: the name a gate leaves in its tree's git directory already tells it, with no change of
  the record's form.
- **Taken**: no fallback, in `own_tree_run`. Its accepted cost: a tree whose last run came before the name was kept is told of
  none until its next (commit e9687a4ef9).
- **Reopens**: a tree's own finished run left unsaid because no name was left for it.

## The other rules the old text carried (2026-12-24, 522 T02)

- **Weighed**: keeping here everything the old guard-table rows said, against leaving each rule to the ident that holds it. One row
  told of feature 295's fixes to four guards and a runner; another also named the live make and the dead producer's waiter.
- **Rejected**: keeping them: the finished-run guard's reading of a waiter is `LIVE_RUN_NOT_ABANDONED.watched_passes`, the dead
  waiter `WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported`, an inserted clause's escaping for its quotes
  `WAIT_BOUNDED_BY_PRODUCER.clause_escaped` (on its card since 523 T25), the periodic report `NO_POLLING.periodic_reports`, a
  `sleep` being a busy-wait only inside a loop `NO_POLLING.busy_waits`, the review-round reading `LATER_ROUND_READS_DIFF`'s and
  the page-session runner `HEADLESS_SESSION_RESUMED`'s, so a copy could drift from its owner.
- **Taken**: each left to its owner, the split 483 T33 made of the same row in `NO_POLLING`. No rule changed.
- **Reopens**: a rule of those rows that its owner does not state.

## Where the code does less than the rule (2026-12-24, 522 T02)

- **Weighed**: the text brought to the code, against the code to the text, where the report misses runs and turn ends.
- **Rejected**: the text to the code: 170 FR-004 asks that the session be told of a finished background run at both moments, and
  no ruling narrowed it; and it would let a failed run still be reported as going.
- **Taken**: `told_once` stands as decided. The report lost at a turn's end is filed as 522 T52; the runs of other targets, and the
  older of two, as 522 T53.
- **Reopens**: a ruling that `make done` alone is owed a report.
- **Reopens**: for 522 T52, a session shown to have read a finished run's line printed at a Stop, or named in that Stop's live-run
  refusal, before its next prompt.
- **Reopens**: for 522 T53, sessions told of two runs ended since their last report being misled by the older, superseded result
  into reporting it as the tree's current state.

## A report at a turn's end that no session read (2026-12-24, 522 T52)

- **Weighed**: how a run finished by a turn's end reaches the session. A line printed at a Stop goes to no model (Claude Code's
  hooks page, read 2026-12-24), a refusal of the same Stop dropped it, and the run was marked told both times.
- **Rejected**: the run left unsaid at a Stop for the next prompt, the first plan of 522 T52: its review found that 170 FR-004 asks
  that the turn not close on the wrong claim, and that a session waiting on a missed end may get no prompt.
- **Rejected**: a refusal for the report alone, against `report_only`.
- **Taken**: added context at a Stop that nothing refuses, which keeps the turn going once; the line beside this guard's own refusal
  where there is one; and the mark only where the line is delivered, in `told_once` and `report_only`.
- **Reopens**: a turn kept going more than once for one run; a run marked told whose line the session never held, as where a
  session's structured output ends its turn all the same.

## How a run that records nothing is known to have ended (2026-12-24, 522 T53)

- **Weighed**: for `told_once`, a record written by every make target, against the harness's own completion
  notice as the event log keeps it, against a note taken at the launch and read against the process table.
- **Rejected**: a record from every target: each recipe would need its own line, and a target added later would be missed again.
- **Rejected**: the notice: its line is written as the notice arrives, so a run whose notice never came would stay unsaid.
- **Rejected**: the gate's, test's and check's targets alone (`LIVE_RUN_NOT_ABANDONED`'s list): the rule names no target, and a
  run of any other may be called still going too.
- **Taken**: the note, one a run, in the tree's git directory. The tree's list of recorded runs holds its newest 20 in place of one, and
  they are said newest first, since a long list shows its first two.
- **Taken**: a subagent's background run left out, in `own_tree_run`: of 11,403 background makes in the
  event log of 2026-11-20 to 12-24, 5,040 were subagents', and 141 of the sessions' own had no notice.
- **Taken**: a gate's record silences its launch's note only where it is stamped between the launch and the run's last word, so a
  later gate's record leaves a killed one to be said. The gate lock lets one gate run in a tree at a time.
- **Taken**: the note is told to the session that launched the run, in `own_tree_run`, not to the first in the tree to ask, which would
  leave the launching session untold. A note its session never asks for is dropped after seven days.
- **Taken**: a log that a later call of the tree wrote is not read, and the result is said to be unknown.
- **Reopens**: a run said to have ended while it still went, or a result misread from a log written over by a call of another tree.

## A make detached inside a foreground call (2026-12-25, 526 T99)

- **Weighed**: how `told_once` learns of a make that a foreground call detaches, whose launch holds no task of the
  harness: the process table read at the call's end, against the command read by the walk that refuses such a run.
- **Rejected**: the table alone: a make over before its call, or one that another session of the tree started meanwhile, would be missed
  or taken for the call's.
- **Rejected**: a run going while anything writes its log, the first plan: its review showed that a daemon a make leaves there would
  keep the finished make unsaid for good.
- **Taken**: the walk, moved to the base crate so that the refusal and the note read one thing, and a run that goes while a make of its
  target lives in the tree or writes its log. Of the 34 detached runs in the guard log of 2026-12-25, 00:00Z to 10:45Z, 27 were
  refused and 7 let through by `DETACH_OK`, all 7 a session's own foreground calls.
- **Taken**: `/dev/null` counted as no log, since two calls that both write to it made the first's result pass for unknown.
- **Reopens**: a detached make said to have ended while it still went, or one that ended and was never said.

## The newest recorded run's line names its record (2026-12-25, 527 T37)

- **Weighed**: "Read it before you report on it" alone, against the same words with the record's path.
- **Rejected**: the words alone: the message check of 2026-12-25 failed them, since they name nothing the session could open.
- **Taken**: the record's path in `told_once`, as an earlier run's line gives it already.
- **Reopens**: a session that opened the record and still could not tell what failed.
