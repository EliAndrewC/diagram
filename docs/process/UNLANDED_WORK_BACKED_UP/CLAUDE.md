Unlanded work is backed up on GitHub: a stop pushes its commits, the tools push `staging` and `develop` when stuck

**At a stop**, by `scripts/sync-with-main.sh`:

- `backed_up_at_stop`: every `done` or `push`, landed or refused, pushes the tree's HEAD unless main or its backup holds it; never a
  save or a `sync-in`. Commit first.
- `saved_without_landing`: `make backup` does that step alone.
- `remote_branch_only`: the backup is GitHub's `backup/<the tree's directory name>`; no local branch.
- `fast_forward_only`: never forced. Where the backup holds commits HEAD lacks, the step says HEAD is NOT backed up and prints the
  fetch, merge and push that resolves it, the GM's to run: ask him.
- `deleted_once_on_main`: every `backup/` branch main holds is deleted at that step; one it does not hold, never.
- `failure_is_one_line`: a failure, or no answer in `SYNC_BACKUP_SECS` (120 s, a GUESS), is one line and leaves the
  stop's outcome as it was. Instead: `make backup` later.
- `off_in_tool_trees`: `SYNC_BACKUP=off`, set by `make land-tooling` and the lane, skips the step.

**When `staging` or `develop` moves**, by the tools (`rust/gate/crates/land_base/src/backup.rs`):

- `staged_pushed_when_stuck`: the branch is pushed to GitHub under its own name only once its oldest commit main lacks is `STAGE_BACKUP_S` old
  (3600 s) or it holds more than `STAGE_BACKUP_COMMITS` (20) such commits, both GUESSES; never forced, never deleted.
- `staged_push_holds_nothing`: the push runs apart from the move, which never waits on the network, and at most `LOCK_WAIT_S`
  (1.0 s, a GUESS) on a lock. A failed push is one log line. By hand: `karo-gate backup-push <branch>`.

**Passes the guards**:

- `guards_pass_it`: the backup's push and its plain delete, typed by hand, are refused by neither the branch guard nor the
  repository-safety guard.

No rule here has an escape: none refuses a command. Owners: local branches `NO_LOCAL_BRANCHES`; force pushes
`HISTORY_NEVER_REWRITTEN`.
