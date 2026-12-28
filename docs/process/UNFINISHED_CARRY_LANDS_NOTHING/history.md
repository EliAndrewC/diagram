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

## Two tasks' entries on one decision are both kept (2026-12-27, S2210)

- **Weighed**: a further attempt after 451 T300 and 495 T29, not enough because the first's added blocks open no `## ` section and the second's
  merge by entry took one list of the two in an `ident.json`. S1587's stop on passages both changed is kept. What refused 178 of 479 hand-ins from 2026-12-26 17:07Z to 12-27 03:00Z, read from the builders' transcripts. A conflict was the
  commonest, 76 of them; next a process rule not judged yet, 40, and questions not answered, 14. Most conflicts outside Rust sources were one
  thing: two tasks each wrote an entry at the end of a decision's `history.md` and a look into the `triggers` of its `ident.json`.
- **Taken**: `conflict_ruled_or_stopped` keeps both entries, and merges the triggers by whole entry as it did the untested tests. Replayed on the
  81 such conflicts from 2026-12-26 17:07Z to 12-28 01:47Z it settles 78, no entry lost, and 39 of the 99 stopped hand-ins would not have stopped,
  29 of the 76 above.
- **Rejected**: the same for any Markdown file: where a section belongs in a guide is a choice, while a history's entries stand each alone. A look both
  sides changed differently still stops, and so does a passage of a Rust source (S1587).
- **Reopens**: a merged history or trigger list lacks an entry one side wrote.

## A withdrawn task's staged move is filed (2026-12-27, S1879)

- **Weighed**: a further attempt after 464 T95, 477 T328, not enough because the rule was too loose: each passed the files of one command, and
  464 T95's `Reopens`, another command that stages for the filing, came true. `make task-withdraw` stages a task's
  move from its open file to its closed one and commits nothing, and `make file-staged` refused that move as unfinished work. On 2026-12-26
  the withdrawal of S1870a took two stopped tries and two commits (e05e404011, d73fab4a76). `make task-move`, which stages too, is S2270's.
- **Taken**: `filing_spares_tick` passes the move where HEAD holds the open file, the index does not, and the closed file there says `withdrawn`.
- **Rejected**: the withdrawal leaving its move unstaged: the closed file, untracked, would then be left out of the filing. Every staged path
  of a task passed: a deletion with no closed file beside it would be filed as a withdrawal.
- **Reopens**: a filing takes a staged task file nobody withdrew, or refuses a withdrawal's move.

## One setting given one value twice takes the later entry (2026-12-28, S1976)

- **Weighed**: `make tiers small-change-lines=100` ran twice on 2026-12-26, at 15:27:09Z (fddb30206e, on `staging`) and 15:28:24Z
  (7c445c4725, on the coordinator's tree, whose record lacked the first). The two differ in the reason and the time, and the second
  stopped the filing of that tree's later commit, 6631c42208, until a merge by hand.
- **Taken**: `keyed_files_by_key` covers the two settings files that commands write, `.settings/switches.toml` and `step-back.toml`. Two
  entries that differ in `why`, `who` or `utc` alone are one decision, and the later is taken. Two different values still stop, and two
  settings added side by side are both kept.
- **Rejected**: `make tiers` reading `staging`'s value first: the reason given second would be lost, the switches with commands of their own
  would need the same, and two trees that set a value before either files would still stop.
- **Reopens**: a filing stops on a settings file whose two sides hold one value, or a merge leaves a setting at a value nobody gave last.

## An end that does not verify says the way on (2026-12-28, S1982)

- **Weighed**: a first attempt, beside S78's for the filing. `carry_verified` named what failed and no step, in `make carry` and in its form
  that commits nothing. To send its reader to run the carry again, to take the pick back, or to say first when nothing is missing.
- **Taken**: `carry_verified` says where to look, when nothing is owed, and otherwise the mend and the command that verifies it.
- **Rejected**: the carry run again alone: with nothing mended it ends the same way. And the mend asked with no look first: this check has refused
  three right resolutions at hand-ins (477 T90, 477 T537, 494 T56), where a change written in would have stood twice.
- **Rejected**: the pick taken back: it is a commit, and `HISTORY_NEVER_REWRITTEN` holds.
- **Rejected**: `MOVED=` and its fellows for `make carry` too: no such end stands in the lane's logs or the builders' reports to 2026-12-28.
- **Reopens**: a reader follows the printed way and the carry still does not verify with a change truly missing.

## An index left behind is put right (2026-12-28, S2024)

- **Weighed**: twice on 2026-12-26 a note's earlier version stood staged with nobody having staged it, S2000's and S1996's, and the filing
  after it was refused. A first attempt at this trouble. The cause is in git: `feature.manyFiles`, which the pool sets, skips the hash at the index's end, and by
  that hash alone a `git status` sees that the index changed since it read it. One that ran across a filing's commit wrote its old copy
  back. Reproduced on git 2.53.0 with a status held by a slow filter: an earlier version staged with the hash skipped, none with it written.
  That a status did it on 2026-12-26 is inferred: nothing logs one.
- **Taken**: `index.skipHash` is set to false beside it (`rust/gate/crates/task_tree/src/builder_tree/large.rs`), which takes the cause away;
  and `filing_spares_tick` puts such an entry right, for one left before the setting or by another program.
- **Rejected**: every `git status` run with `--no-optional-locks`: sessions and git's own tools run it too. The filing's repair alone: a
  commit made by hand meanwhile would still take the old version in.
- **Reopens**: a filing says it put an index entry back more than once a week (a GUESS), or puts back one somebody had staged.

## Entries, findings, rows and notes that stand alone are kept from both sides (2026-12-28, S1280)

- **Weighed**: a further attempt after 451 T300, 464 T118, 477 T501, 493 T24, S124, S1976, 495 T29, S2210, 461 T73, 477 T65, 477 T90 and S1982, not enough because other:
  each mended the kind it had met. S2210 kept two entries added at the end of a
  history, and stopped where `staging` had rolled that history over meanwhile, which git reads as one passage both changed. 493 T24 passed over
  the list of builders' steps as a person's decisions. **The cause**: such a conflict is one of place, and the rules asked git's lines.
- **Taken**: `conflict_ruled_or_stopped` merges a history by entry over its file and parts, and keeps findings of an audit page, rows that list code,
  folded-in notes beside a filled plan section, and names in a Makefile's list. `keyed_files_by_key` takes in the builders' steps, by field within a row.
  `carry_verified` holds an entry wherever it stands, and a resumed hand-in writes each `refs.json` anew.
- **Rejected**: sections of any Markdown file, as S2210 has it. Code: `mod` lines and test cases too. A verdict on one step that both sides gave differently.
- **Rejected**: a rule for `plan-review.json`, asked by the filing: S1518 took that file out of git.
- **Reopens**: a merged history, audit page or step's row lacks what one side wrote, or holds it twice.
- **Measurements**: `measurements/2026-12-28/s1280-stopped-carries/`: of 316 carries that stopped from 2026-12-26 to 12-28, 47 pass by the rules as they
  stood and 72 by these; of the 104 of 2026-12-28, 1 and 22. The 13 histories merged lost no entry and doubled none.
