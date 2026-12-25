## A landing over unfinished work is refused (2026-11-26, 451 T292)

- **Weighed**: a third landing ran over an unfinished cherry-pick and ticked a task whose code was not in the push. The states to
  refuse; where to ask; whether to give an escape.
- **Taken**: `unfinished_refused` for an operation in progress, an unmerged path and a staged change; `asked_first`, before and apart
  from the first pass; `finishing_command`, with no escape. `why.md` gives the reasons.
  Past 6 paths the code prints a command that does not run, a fault filed as 526 T65.
- **Rejected**: no other option is recorded.
- **Reopens**: more than 1 in 50 of the last 50 landed tasks had a landing refused over work that was not unfinished, as sessions
  report it (a GUESS), or one more landing lacks its task's code.

## A paused pick and a mailbox apply are read too (2026-11-26, 451 T292)

- **Weighed**: whether to read a pick paused between two commits, and how to tell a mailbox apply from a rebase. The text of 451 T292
  names neither state and records no reason for reading them.
- **Taken**: `unfinished_refused` reads git's list of the commits still to come, and tells the apply from the rebase, so that
  `finishing_command` prints the right command for each.
- **Rejected**: printing a rebase's continue: the project rewrites no history, so it is only taken back.
- **Reopens**: git leaves work standing in a state the rule does not read.

## A builder's commit is carried by one command (2026-11-26, 451 T292)

- **Weighed**: the third unfinished carry-over, 451 T270's, was a hand cherry-pick stopped on a task list conflict.
- **Taken**: `carried_by_command`, with `conflict_ruled_or_stopped` for the task list and the review record, and `carry_verified` at
  its end.
- **Rejected**: no other option is recorded.
- **Reopens**: more than 1 in 5 of the last 50 landed tasks had a carry by `make carry` stop on a conflict of one repeated shape (a
  GUESS). Each stopped carry is taken as a task of its own, so the share is a bound.
- **Measurements**:
  - `measurements/results/2026-12-24T20-42-46Z/`: of 42 runs of `make carry` 16 stopped, and of 4,821 hand-in applies 684. The log does not say which
    of them had one repeated shape.

## The carry's code resolves more kinds of file than the rule (2026-11-26, 451 T300 and 451 T399)

- **Weighed**: 30 carries of one day had conflicted, and only 16 of them carried untouched under the first rules (the replay in
  `docs/records/measurements/2026-11-26/carry-replay/`: the 30 in `t300-plain.txt`, the 16 in `t300-before.txt`).
- **Taken**: the code gained rules for plans, requests, generated pages, prose, added blocks and line-per-record files. Replayed,
  all 30 carried untouched (`t300-job2.txt` there). No ruling that widened `conflict_ruled_or_stopped` was found, so its text stands
  as first decided and the difference is filed as 527 T52.
- **Rejected**: git's `union` merge for line-per-record files, which cannot drop a record that one side pruned (451 T399's plan
  section, `specs/451-time-retro-and-efficiency/archive/plan-done/059-T307-T410.md`).
- **Reopens**: a ruling widens the rule to these kinds of file, or one of the code's rules gives a result that a person has to mend.

## The hand-in's form commits nothing (2026-11-27, 461 T05)

- **Weighed**: a hand-in lays a builder's commit onto the base uncommitted, runs the landing's first pass over the tree as it then
  stands and commits it there itself. The carry's own end asks that nothing is staged, and here every path applied stands staged.
- **Taken**: `carry_verified` has an end of its own for this form: nothing in progress, nothing unmerged, and each non-spec file
  of the commit held by the working tree. The conflict rules are the carry's.
- **Rejected**: no other option is recorded.
- **Reopens**: a hand-in verified by this end commits without a file of its commit.

## A change HEAD already holds is no loss (2026-11-28, 461 T73)

- **Weighed**: a carry was called not verified though the base held its rows, among others added since, and it stopped a batch.
- **Taken**: `carry_verified` counts a file as held where HEAD has the commit's change, told by counting the lines it added and removed.
- **Rejected**: applying the commit's patch in reverse, which 461 T73 itself proposed. Its text does not record why that was not taken.
- **Reopens**: a carry is called verified while a line of its commit is missing.

## The filing passes the tick's own staged files (2026-11-30, 464 T95)

- **Weighed**: a tick stages its archive writes, and the next filing refused them as unfinished work, so the session committed by hand.
- **Taken**: `filing_spares_tick`: the filing commits those paths with its own message.
- **Rejected**: no other option is recorded.
- **Reopens**: another command of the project stages files and leaves them for the filing.

## The tick decides a task line both sides changed (2026-11-30, 464 T118)

- **Weighed**: a ticked line met a new tag on the same open line, and the filing stopped for a hand merge.
- **Taken**: the code lets the side that ticked or removed a task win over an edit of its open box. No ruling that widened
  `conflict_ruled_or_stopped` to this was found either, so its text stands and 527 T52 holds this case too.
- **Rejected**: no other option is recorded.
- **Reopens**: a ruling widens the rule to this case, or an edit lost this way was one the closed task needed.

## A deletion the base made and the resolution kept is held (2026-12-07 and 2026-12-19, 477 T65 and 494 T54)

- **Weighed**: a hand-in resolved by keeping the base's deletion was refused as having dropped its own file; later the same happened to
  a file the hand-in had moved.
- **Taken**: `carry_verified` counts a kept deletion as held, and follows a move back to the path the base deleted where the moved copy
  changed nothing but paths.
- **Rejected**: holding a moved copy with any other change, which is work that would be lost.
- **Reopens**: a file is dropped at a hand-in as the base's deletion though the task had changed it.

## The filing passes a staged roll-over (2026-12-09, 477 T328)

- **Weighed**: `make task-add` rolled a plan past the md-size bar over into parts and staged them. 477 T328 made the roll-over; its
  text records no reason for the filing's pass.
- **Taken**: `filing_spares_tick` passes a staged file of a rolling series, or one of its parts, where the file the index holds,
  read whole with its parts, is HEAD's.
- **Rejected**: no other option is recorded.
- **Reopens**: a staged roll-over passes though it changed what its file reads.

## Where the code and the text disagreed at the close-out (526 T53, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `asked_sparing` in `unfinished.rs` (526 T65): past SHOWN = 6 paths, `shown()` puts "and `<n>` more" inside the printed `git add -- {names}` and `git restore --staged -- {names}`, so the command does not run as printed.
- **Taken**: the text stands, decided before the conversion ("each line ending in the command that finishes it"), and the code is to follow, filed as 526 T65.
- **Rejected**: the text brought to the code: it would accept what the faults do: a session stopped on more than 6 unmerged or staged paths is given a command that git refuses, and must list the paths by hand.
- **Reopens**: a stop on more than 6 paths that a session finishes by the printed command exactly as it stands, "and `<n>` more" included (526 T65).

## Where the code and the text disagreed at the close-out (526 T53, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `resolve_all` in `resolve.rs` (527 T57): the rules this unit applies also resolve plan.md, request.md, .jsonl, prose, ident.json, claims-index, union and added-block conflicts, and by `settled` a tasks.md hunk both sides changed.
- **Taken**: the text stands, decided before the conversion ("keeps both sides where each only added a `specs/*/tasks.md` list line or a `plan-review.json` entry, stops on any other conflict"), and the code is to follow, filed as 527 T57.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes: make carry commits its own merge of such a file and exits 0 where the decision leaves the pick standing for a person.
- **Reopens**: more than 1 in 5 of the last 50 landed tasks had a carry stopped on a plan.md, request.md, prose or .jsonl hunk that a person then resolved to the text the carry's own rule for that file would have written (a GUESS; each stopped carry is taken as a task of its own, so the share is a bound) (527 T57).
