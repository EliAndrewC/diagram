## A landing over unfinished work is refused (2026-11-26, 451 T292)

- **Weighed**: a third landing ran over an unfinished cherry-pick and ticked a task whose code was not in the push. The states to
  refuse; where to ask; whether to give an escape.
- **Taken**: `unfinished_refused` for an operation in progress, an unmerged path and a staged change; `asked_first`, before and apart
  from the first pass; `finishing_command`, with no escape. `why.md` gives the reasons.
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
  `docs/process/UNFINISHED_CARRY_LANDS_NOTHING/measurements/2026-11-26/carry-replay/`: the 30 in `t300-plain.txt`, the 16 in
  `t300-before.txt`).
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

## A dropped change is named by its resolver (2026-12-07, 477 T90; 2026-12-14, 477 T537; 2026-12-19, 494 T56)

- **Weighed**: three right resolutions that `carry_verified` refused as a change dropped, with no way through: code the base had moved
  to another file (477 T90), a change the base already held in its own form under an arbiter's ruling (477 T537), and code the base had
  since reverted (494 T56). The second was committed by hand past the hand-in's checks (`ask:t515-hand-in`, 90f1884a89): three constants stood
  unregistered, and lane-474 to lane-478 landed nothing.
- **Taken**: `dropped_change_named`, one name for each case, each checked, for the reasons `why.md` gives.
- **Rejected**: finding a moved change by reading the lines: of the three lines one hand-in had moved, one stood alike in its new file, so a
  rule that guessed would pass a careless drop (477 T90's commit, 001f62b6e5).
- **Rejected**: a list of waived files given by the builder: the ruling was scoped to two files (`ask:t515-hand-in`), and a list could go past it
  (477 T537's plan section, T537-D1).
- **Reopens**: more than 1 in 50 of the last 50 landed tasks had its hand-in committed onto `staging` by hand past a dropped change
  (a GUESS).

## An archived section wins over an edit of it (2026-12-13, 477 T501)

- **Weighed**: `develop` had archived the plan sections of 477 T457 and 483 T58 at their ticks while `main` held them open and edited, so
  every handout's merge of the two stopped and landing froze.
- **Taken**: `archived_section_wins`, as 477 T501's line rules, in the carry too, so `conflict_ruled_or_stopped` names it as its one
  exception.
- **Rejected**: telling which side archived from the merge base: a pick's resolve has no base commit at hand, and the count of copies tells a
  reopened task's second copy from the older one both sides hold (477 T501's plan section, decision (a)).
- **Reopens**: an edit carried into an archive part loses words a person has to put back.

## The branches' own merges go by block and by section (2026-12-08, 477 T221, T224, T231, T233, T234 and T235)

- **Weighed**: git's text merge laid 477 T220's task block twice, and `develop` stayed where it was on the doubled id; and a tick that did
  not merge with `staging` left 7 promoted tasks unticked (check-1933).
- **Taken**: `branch_merges_ruled_alike`, in the merge under `staging`, a filing's lay and the promotion's merge alike. Tried on six shapes
  of a block both sides hold, the old merges laid it twice in three, with no conflict reported (477 T233 and T234).
- **Rejected**: making the tick again on `staging`'s tip: every check of the tick would run twice, on a tip whose own state can refuse
  it, and a retry would meet the same conflict (477 T224's commit, 0e5101e943; its task line proposed the option).
- **Reopens**: a task block is laid twice or lost by a merge of the two branches.

## Where these three rules stand (2026-12-25, 528 T60)

- **Weighed**: where the three rules of the entries above, `dropped_change_named`, `archived_section_wins` and `branch_merges_ruled_alike`,
  belong: this decision, `ROUND_ARBITER_RULES_AT_TRIPWIRE`, `FILING_REPLAYED_NEVER_MERGED` and `TASK_TICK_BRANCH`, by
  `docs/process/placement-checklist.md`. The hand-in's account of its tasks, surveyed with them, was weighed too.
- **Taken**: this decision for the three: each says when work brought over is whole and when it stops, so changing one means weighing
  `carry_verified` or `conflict_ruled_or_stopped` again. The account of the tasks went to `TASK_TICK_BRANCH.hand_in_accounts_for_tasks`.
- **Rejected**: `ROUND_ARBITER_RULES_AT_TRIPWIRE`, which says what a ruling binds, and only one of the three names rests on a ruling;
  `FILING_REPLAYED_NEVER_MERGED`, which covers a filing's own commits on `staging` and leaves the promotion's merges out.
- **Rejected**: `TASK_TICK_BRANCH`, for the three: no reason is recorded.
- **Reopens**: one of the three is changed for a reason that weighs neither of those two rules.

## Files a tool writes under keys are merged by key (2026-12-25, 493 T24)

- **Weighed**: hand-ins and merges of `staging` stopped on `claims-index.json` and `claims-blocks.json` though no claim was in question
  (477 T577's measurement of 2026-12-15, episodes B6 and B7; three of five close-outs run at once on 2026-12-22). Regenerating them;
  a rule for the two; a rule for every such file.
- **Taken**: `keyed_files_by_key`, for every tracked file that a tool writes under keys and commits rewrite, in the carry and as git's
  driver, with a test that refuses a new file with neither a rule nor a reason.
- **Rejected**: regenerating the claims' files, which hold review state no tool can make again. Git's text merge after a rule stops: two
  sides that disagree on one record can differ in different lines of it, and the text merge joins them into a record neither wrote.
- **Reopens**: a merge writes a record neither side held, or a claim both sides answered is found to have lost a check.

## `make carry` asks the decided rules alone (2026-12-25, 527 T57)

- **Weighed**: which callers of the carry's rules to hold to `conflict_ruled_or_stopped`: `make carry` alone, or the hand-in, the filing and
  the taking of main too. The rules added for those (451 T300, 451 T399, 464 T118) had reached `make carry`, which commits the merge itself.
- **Taken**: `make carry` alone. It stops, with nothing resolved, on every conflict but the task list's added lines, the review record, and what
  `archived_section_wins`, `keyed_files_by_key` and `LOG_ENTRY_IN_ITS_OWN_FILE.committed_log_merges_by_union` settle.
- **Rejected**: the other callers in the same change. `FILING_REPLAYED_NEVER_MERGED` and `REPAIR_TREE_AT_ITS_REF.conflict_handed_out` rest on the
  wider rules, and no ruling narrows them; 527 T52 holds the question. The cost differs too: by the
  counts under that entry on the one command, 3 of 42 runs of `make carry` had resolved a conflict, and 1,737 of 4,821 hand-in applies.
- **Reopens**: 527 T52 is ruled, or the trigger of the entry on the carry's one command above.

## The hand-in, the filing and the taking of main keep their wider rules (2026-12-25, S1468)

- **Weighed**: the question 527 T52 held, moved to S1468: a ruling that widens `conflict_ruled_or_stopped` to the kinds of file the code
  resolves, or code that stops on them.
- **Taken**: the coordinating session's ruling of 2026-12-25: the three keep their wider rules, the rule names each kind they resolve, and a
  kind that lost or doubled work in past applies stops instead. Looked at by kind, two did. A task line lost a
  one-word edit where the other side had rolled its box into a part (494 T83); 494 T96 mended that the next day, so the kind stands. Prose
  both sides changed, merged by words, lost an edit of 481 T13, and nothing has mended it: it is to stop, filed as S1587; until that lands the code still merges it, and the rule says so.
- **Rejected**: a stop on every kind the rule had not named: 1,737 of 4,821 hand-in applies had resolved a conflict, and a stop on each would
  hold the landings.
- **Reopens**: a merge of one of the named kinds loses or doubles work.
- **Measurements**:
  - `measurements/2026-12-25/s1468-past-applies/`: 2,333 applies that resolved a conflict, 2026-12-02 to 2026-12-25; of those compared on their
    landed commits, 1 of 26 prose merges and 1 of 67 task-line merges lost an edit, and none of any other kind.

## The plan review record is carried no more (2026-12-25, S1518)

- **Weighed**: whether `make carry` still merges a `plan-review.json` both sides added to, once `PLAN_REVIEWED_BEFORE_TICK.one_record_every_tree`
  put the verdicts outside git and the trees handed out before it had handed in.
- **Taken**: `conflict_ruled_or_stopped` names the task list alone. No commit carries a verdict, so the record's merge has nothing to merge.
- **Rejected**: keeping the merge for a late file: none is left to come, and a conflict in one stops the carry, which names it.
- **Reopens**: a carry stops on a `plan-review.json`.

## The done files are joined by section (2026-12-26, S124)

- **Weighed**: why two hand-ins that each archive a plan section still stopped on `plan-done.md`, though a rule joined them. The rule read
  only text added at the end, and itself puts the incoming section before the other's, so the hand-in after two others met a file it could not read.
- **Taken**: `conflict_ruled_or_stopped` finds each side's added sections wherever they stand, in `tasks-done.md` too;
  `branch_merges_ruled_alike` asks the same rule, where a promotion had stopped on the same file.
- **Rejected**: git's `union` merge for the two files: it joins lines, and can lay one section's heading among another's lines.
- **Reopens**: a merge of these files loses a section or keeps one twice.

## The printed command names every path (2026-12-26, S1433)

- **Weighed**: a refusal over more than six paths put its prose's "and 3 more" inside the command, which git refused; a name with a space
  or a letter git escapes broke the command too.
- **Taken**: `finishing_command` holds at any number of paths: the prose names six and counts the rest, the command names all, quoted
  for bash. The no-commit apply's unmerged line quotes its paths the same way.
- **Rejected**: a command that takes the whole tree (`git add -A`, `restore --staged .`): it would also take paths the refusal does not
  name, a tick's spared archive files among them.
- **Reopens**: a printed finishing command fails when run as printed, or is too long for one.

## Prose both sides changed stops (2026-12-26, S1587)

- **Weighed**: a further attempt after 451 T300 and S1468, not enough because a plain bug in the first's merge by words lost an edit, which the
  second found and left to this task. What S1468's ruling asked, that prose both sides changed stops, against a narrower stop on the one form that lost the edit:
  a change both sides made alike, beside another they made apart.
- **Taken**: `conflict_ruled_or_stopped` stops on every passage both sides changed, and names the passage. Lines one side added beside a
  line the other reworded are one such passage to git, so they stop too.
- **Rejected**: the narrower stop. The ruling stops the kind, and two edits whose words do not meet can still say two things.
  Also a stop on an archived plan section the other side edited: `archived_section_wins` says that merge does not stop, and its two copies are still merged by words.
- **Reopens**: more than 1 in 5 of the hand-ins of a week stop on prose alone (a GUESS).
- **Measurements**: of the 2,500 applies the event log calls `resolved`, 2026-12-02 to 2026-12-26, 64 (51 tasks) held a `.md` or `.rs` passage that
  both sides changed, outside `specs/`, the review ledger and the reviewer's notes: each path merged again by `git merge-file --diff3`, a hunk
  with base lines counted. 20 of them came on 2026-12-25, a day of 167 stops, and 10 on 2026-12-26, a day of 165.

## A task's file is followed by its id (2026-12-26, S1548)

- **Weighed**: a further attempt after S1468, not enough because it stops the merge by words, built the same day as S1587, and does not choose
  the file. S1523's hand-in of 2026-12-25 wrote 19 lines for S1532 into S1314's file. Both had closed on the new base; S1532's file was
  rewritten as it closed, so git, which finds a moved file by likeness, took S1314's stub for it. The conflict it met there was settled by the merge
  by words, which S1587 has stopped since, and nothing was said. The hand-in had also taken in four task files that a script of
  the coordinating session had written into its tree (S2106), and said nothing; 462 T626 had met other agents' edits swept into a filing.
- **Taken**: `task_file_by_id`: the commit is written again with each task's file where the base holds that id, before any pick; and
  `others_files_said`, a notice.
- **Rejected**: git's rename search switched off: every edit of a task closed meanwhile would stop. A refusal in place of the notice: 34 of
  the week's 1,890 hand-ins changed another standalone task's file; of the ten closed
  files among them, nine were meant.
- **Reopens**: a carry puts a change into another task's file, or a file named by the notice turns out to be no edit of its builder's.

## The merge of staging and develop has no rule for a tasks.md (2026-12-26, S2100)

- **Weighed**: a further attempt after 477 T221 to T235, not enough because the lists their rules merge are gone from open features. Every
  rule that merges a `tasks.md` taken out, now that no open feature has one (`TASK_IS_ITS_OWN_FILE.no_list_in_open`), or
  only those that no commit of before S1536 can still reach. That day `origin/main` (9a7fb23c19) lacked 9,618 commits of `develop`,
  1,710 of `staging`'s commits past it touched a `tasks.md` or `tasks-done.md`, and no unmerged branch or builder's tree did but three old backups.
- **Taken**: `branch_merges_ruled_alike` says nothing of a task block: both branches of that merge hold S1536. The union, the block laid
  once and the box left out beside its archive are gone from it.
- **Rejected**: the carry's own rules, the pick of a commit onto main and the pulls' `tasks` driver taken out too. A batch to main that
  holds a change out copies each commit singly (74 `held-out` lines, the last on 2026-12-21), and `staging` then takes the copies.
- **Reopens**: `origin/main` holds S1536 (04d9fc7b1f): the rest goes, but what a closed feature's list needs. Or such a merge stops on a closed feature's `tasks.md`.
