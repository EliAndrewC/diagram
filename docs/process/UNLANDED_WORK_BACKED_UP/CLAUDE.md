Unlanded work is backed up off the machine: each stop pushes its commits to a branch on GitHub until main has them

**At a stop**, by `scripts/sync-with-main.sh`:

- `backed_up_at_stop`: every `done` or `push`, landed or refused, ends by pushing the tree's HEAD, unless main or its backup holds it
  already. Never at a save or a `sync-in`. Only commits go: commit first.
- `saved_without_landing`: `make backup` does the same step alone, by hand: no landing, no gate run.
- `remote_branch_only`: the backup is the branch `backup/<the tree's directory name>` on GitHub; no local branch is made.
- `fast_forward_only`: a backup is never forced. One holding commits HEAD lacks is left as it is; the step says HEAD is NOT backed up
  and prints the fetch, merge and push that resolves it. That command is the GM's to run: ask him, never run it unasked.
- `deleted_once_on_main`: a backup main holds is deleted, the tree's own and, by a sweep at the same step, every other `backup/`
  branch; one main does not hold is never deleted. Each delete goes through only while the branch stands at the tip judged.
- `failure_is_one_line`: a push or delete that fails, or gets no answer in `SYNC_BACKUP_SECS` (120 s, a GUESS), is one line naming
  the reason; the stop ends as it would have. Instead: `make backup` once GitHub answers.
- `off_in_tool_trees`: `SYNC_BACKUP=off`, set by `make land-tooling` and the lane for their own landings, skips the step.

**Passes the guards**:

- `guards_pass_it`: the backup's push and its plain delete, typed by hand, are refused by neither the branch guard nor the
  repository-safety guard.

No rule here has an escape: none refuses a command. Owners: local branches `NO_LOCAL_BRANCHES`; force pushes
`HISTORY_NEVER_REWRITTEN`. The backup push of `staging` and `develop` belongs to no decision yet.
