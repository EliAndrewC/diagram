Nothing lands over an unfinished carry-over, and a carry, hand-in or tool merge brings work over whole or stops

- `unfinished_refused`: a landing or a push is refused while a cherry-pick, merge, revert, rebase or mailbox apply is in progress in
  the tree, a pick paused between two commits included; while a path is unmerged; or while staged changes stand uncommitted.
- `asked_first`: `make land`, `make land-tooling` and the push of `scripts/sync-with-main.sh` ask it before anything else.
- `finishing_command`: each refusal ends in the command that finishes the work or takes it back; a rebase is only taken back. There
  is no escape: run the command, then land again.
- `filing_spares_tick`: `make file-staged` asks the same, but passes the archive files a tick staged, a staged roll-over that
  leaves its file reading the same and the move of a task `make task-withdraw` closed, and commits them itself.
  A staged path nobody staged, an earlier HEAD's copy (of the last 50, a GUESS) where the file on disk is HEAD's own, it puts back to
  HEAD's in the index, and says so.
- `carried_by_command`: a builder's commit reaches the tree that carries it by `make carry FROM=<worktree> [COMMIT=<sha>]`, never by
  a hand `git cherry-pick`.
- `conflict_ruled_or_stopped`: `make carry` keeps both sides where each only added a `specs/open/features/*/tasks.md` list line,
  and stops on any other conflict, printing the next command. Three kinds it settles by another rule: `archived_section_wins`,
  `keyed_files_by_key`, and the files `.gitattributes` gives git's `union` merge, whose two sides are both kept.
  A hand-in, a filing and the taking of main also resolve these, and stop on any other: a plan, by section; a task's line that one side
  ticked or removed, over the other's edit of its open box; a feature's archive index and parts, and its `tasks-done.md` and
  `plan-done.md`, by section; dated sections both sides added to a `request.md`;
  the make page and a `refs.json`, regenerated; a `.jsonl`, by record; whole lines or blocks both sides added at one place; a decision's
  history, by entry, over its file and its rolled-over parts; findings both added to a page of `docs/process/audits/`; rows both added to a
  table that lists code; notes folded into a task's file beside its filled section; the `waits-on:` and `touches:` of a task's file, each as a set, what either side took out gone; names both added to a Makefile's list of them; a page's checks brief, where one side's text opens with the other's; the reviewer's notes, by
  item; and an `ident.json`, each of its lists by entry and a look by figure. A passage of any
  other file that both sides changed stops, prose as code, though their words do not meet.
- `keyed_files_by_key`: a file a tool writes as records under keys (the claims' indexes and their stores, the guard messages' verdicts,
  the task map, the glossary and its variants, a feature's `measurements.json`,
  `rust/Cargo.lock`, `.settings/switches.toml`, `step-back.toml` and `agent-models.json`, the builders' steps, the names a setting may have, the modules past the cap of tests on the real git) is merged record by record in the carry and in every
  `git merge`: a record one side changed is that side's, and one both changed differently stops, its key named and the path left
  unmerged. Of two answers to one claim, the one that leaves it owed a check wins, else the later. Of two entries giving a setting one
  value, the later wins; two values stop. Of a builders' step whose row both changed, in different fields, both are taken. A new file must have a rule or a
  stated reason (`rust/gate/crates/land_carry/src/carry/keyed/tests/tree.rs`). The driver is set by `make git-settings`.
- `carry_verified`: a carry ends by checking that nothing is in progress, unmerged or staged and that each non-spec file of the
  commit is held; a failed check exits 1. An entry of a decision's history is held in whichever of its files it stands. A hand-in that
  goes on after a stop writes the `refs.json` files its work changed anew and compares none. A hand-in is not asked for staged paths. Instead, for a file not held: nothing is owed where the
  tree has the change in another file or another form; otherwise write it in, commit it, and run `make carry COMMIT=<sha>` again. After
  `make carry-stacked`, `git add` it, commit nothing, and run that again.
- `dropped_change_named`: a hand-in that dropped its change to a file outside `specs/` is refused until its next run names why:
  `MOVED="<file>=<the file it moved to>"`, `REVERTED="<the base's revert>"` or `RULED="<the round arbiter's trigger>"`. A name that
  does not hold is refused.
- `task_file_by_id`: a change of a task's file goes into the file that holds that task on the new base, open or closed, never into one like it.
  Where both changed one line, or the base has the task nowhere, the carry stops at that task's file.
- `others_files_said`: a hand-in names each file under `specs/` it changes that is not its own task's or feature's, but one it adds. Read
  each; report one you did not edit.
- `archived_section_wins`: where one side of a merge archived a plan section and the other edited it, the section leaves the open plan
  and the edit goes into its archive part; the merge does not stop for it.
- `branch_merges_ruled_alike`: a tool's merge of `staging` and `develop` merges `specs/open/features/*/plan.md` by section, and
  `tasks-done.md` and `plan-done.md` as a hand-in does. Where no rule covers a conflicted path, a closed feature's `tasks.md` among
  them, the merge is not made.
