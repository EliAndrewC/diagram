Nothing lands over an unfinished carry-over, and a carry, hand-in or tool merge brings work over whole or stops

- `unfinished_refused`: a landing or a push is refused while a cherry-pick, merge, revert, rebase or mailbox apply is in progress in
  the tree, a pick paused between two commits included; while a path is unmerged; or while staged changes stand uncommitted.
- `asked_first`: `make land`, `make land-tooling` and the push of `scripts/sync-with-main.sh` ask it before anything else.
- `finishing_command`: each refusal ends in the command that finishes the work or takes it back; a rebase is only taken back. There
  is no escape: run the command, then land again.
- `filing_spares_tick`: `make file-staged` asks the same, but passes the archive files a tick staged and a staged roll-over that
  leaves its file reading the same, and commits them itself.
- `carried_by_command`: a builder's commit reaches the tree that carries it by `make carry FROM=<worktree> [COMMIT=<sha>]`, never by
  a hand `git cherry-pick`.
- `conflict_ruled_or_stopped`: the carry keeps both sides where each only added a `specs/*/tasks.md` list line or a
  `plan-review.json` entry, and stops on any other conflict but the one `archived_section_wins` settles: the pick
  is left standing, and the files and the next command are printed.
- `carry_verified`: a carry ends by checking that nothing is in progress, unmerged or staged and that each non-spec file of the
  commit is held; a failed check exits 1. A hand-in's form, which commits nothing, is not asked for staged paths.
- `dropped_change_named`: a hand-in that dropped its change to a file outside `specs/` is refused until its next run names why:
  `MOVED="<file>=<the file it moved to>"`, `REVERTED="<the base's revert>"` or `RULED="<the round arbiter's trigger>"`. A name that
  does not hold is refused. A change dropped for any other reason is put back in its file.
- `archived_section_wins`: where one side of a merge archived a plan section and the other edited it, the section leaves the open plan
  and the edit goes into its archive part; the merge does not stop for it.
- `branch_merges_ruled_alike`: a tool's merge of `staging` and `develop` merges `specs/*/tasks.md` by task block and `specs/*/plan.md` by
  section, and lays a task block both sides hold once, also where git reports no conflict. Where the two copies of a block differ, or
  no rule covers a conflicted path, the merge is not made. What follows is `FILING_STRAIGHT_TO_DEVELOP`'s: `conflict_laid_as_addition`
  for a filing, `green_promoted_over_filings` for a promotion.
