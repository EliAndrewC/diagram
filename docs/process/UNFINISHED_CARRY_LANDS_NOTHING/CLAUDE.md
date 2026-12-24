Nothing lands or is pushed over an unfinished carry-over, and `make carry` brings a builder's commit over whole or stops

- `unfinished_refused`: a landing or a push is refused while a cherry-pick, merge, revert, rebase or mailbox apply is in progress in
  the tree, a pick paused between two commits included; while a path is unmerged; or while staged changes stand uncommitted.
- `asked_first`: `make land`, `make land-tooling` and the push of `scripts/sync-with-main.sh` ask it before anything else.
- `finishing_command`: each refusal ends in the command that finishes the work or takes it back; a rebase is only taken back. There
  is no escape: run the command, then land again.
- `filing_spares_tick`: `make file-staged` asks the same, but passes the archive files a tick staged and commits them itself.
- `carried_by_command`: a builder's commit reaches the tree that carries it by `make carry FROM=<worktree> [COMMIT=<sha>]`, never by
  a hand `git cherry-pick`.
- `conflict_ruled_or_stopped`: the carry resolves a conflict only where a rule for that kind of file gives the one right result, as
  where both sides only added list lines to a `specs/*/tasks.md`. Any other conflict stops it: the pick is left standing, and the
  files and the next command are printed.
- `carry_verified`: a carry ends by checking that nothing is in progress, unmerged or staged and that each non-spec file of the
  commit is held; a failed check exits 1.
