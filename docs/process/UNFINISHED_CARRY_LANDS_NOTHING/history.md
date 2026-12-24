## A landing over unfinished work is refused (2026-11-26, 451 T292)

- **Weighed**: a third landing ran over an unfinished cherry-pick and ticked a task whose code was not in the push. The states to
  refuse; where to ask; whether to give an escape.
- **Taken**: `unfinished_refused` for an operation in progress, an unmerged path and a staged change; `asked_first`, before and apart
  from the first pass; `finishing_command`, with no escape. `why.md` gives the reasons.
  Past 6 paths the code prints a command that does not run, a fault filed as 526 T65.
- **Rejected**: asking it together with the first pass's other refusals. That pass commits on its way, and a first pass that only asks
  would be a second path through every gate, for a tree the first refusal already stops.
- **Reopens**: over the last 50 landed tasks, more than 1 refusal in 20 stops work that was not unfinished (a GUESS), or one more
  landing lacks its task's code.

## A paused pick and a mailbox apply are read too (2026-11-26, 451 T292)

- **Weighed**: a pick of several commits stopped between two leaves a clean status and none of the usual marks, and `git am` keeps its
  state in a directory a rebase uses too.
- **Taken**: `unfinished_refused` reads git's list of the commits still to come, and tells the apply from the rebase, so that
  `finishing_command` prints the right command for each.
- **Rejected**: printing a rebase's continue: the project rewrites no history, so it is only taken back.
- **Reopens**: git leaves work standing in a state the rule does not read.

## A builder's commit is carried by one command (2026-11-26, 451 T292)

- **Weighed**: each unfinished carry-over was a hand cherry-pick, stopped by a conflict in the files every task writes.
- **Taken**: `carried_by_command`, with `conflict_ruled_or_stopped` for the task list and the review record, and `carry_verified` at
  its end.
- **Rejected**: keeping both sides of any conflict in a task list. Two sides rewriting one task's line are a choice, and a wrong
  keep-both in code is worse than a stop.
- **Reopens**: more than 1 in 5 of the last 50 carries by `make carry` stop on a conflict of one repeated shape (a GUESS).
- **Measurements**:
  - `measurements/results/2026-12-24T20-42-46Z/`: of 42 runs of `make carry` 16 stopped, and of 4,821 hand-in applies 684. The log does not say which
    of them had one repeated shape.

## The conflict rules are widened to the files tasks share (2026-11-26, 451 T300 and T399)

- **Weighed**: 30 carries of one day had conflicted, and only 16 of them carried untouched under the first rules.
- **Taken**: `conflict_ruled_or_stopped` gains rules for plans, requests, generated pages, prose, added blocks and line-per-record
  files. Replayed, all 30 carried untouched.
- **Rejected**: git's `union` merge for line-per-record files, which cannot drop a record that one side pruned.
- **Reopens**: a rule gives a result that a person has to mend.

## A change HEAD already holds is no loss (2026-11-28, 461 T73)

- **Weighed**: a carry was called not verified though the base held its rows, among others added since, and it stopped a batch.
- **Taken**: `carry_verified` counts a file as held where HEAD has the commit's change, told by counting the lines it added and removed.
- **Rejected**: applying the commit's patch in reverse, which failed on that very file, since its context had moved.
- **Reopens**: a carry is called verified while a line of its commit is missing.

## The filing passes the tick's own staged files (2026-11-30, 464 T95)

- **Weighed**: a tick stages its archive writes, and the next filing refused them as unfinished work, so the session committed by hand.
- **Taken**: `filing_spares_tick`: the filing commits those paths with its own message.
- **Rejected**: no other option is recorded.
- **Reopens**: another command of the project stages files and leaves them for the filing.

## The tick decides a task line both sides changed (2026-11-30, 464 T118)

- **Weighed**: a ticked line met a new tag on the same open line, and the filing stopped for a hand merge.
- **Taken**: `conflict_ruled_or_stopped` lets the side that ticked or removed a task win over an edit of its open box.
- **Rejected**: no other option is recorded.
- **Reopens**: an edit lost this way was one the closed task needed.

## A deletion the base made and the resolution kept is held (2026-12-07 and 2026-12-19, 477 T65 and 494 T54)

- **Weighed**: a hand-in resolved by keeping the base's deletion was refused as having dropped its own file; later the same happened to
  a file the hand-in had moved.
- **Taken**: `carry_verified` counts a kept deletion as held, and follows a move back to the path the base deleted where the moved copy
  changed nothing but paths.
- **Rejected**: holding a moved copy with any other change, which is work that would be lost.
- **Reopens**: a file is dropped at a hand-in as the base's deletion though the task had changed it.
