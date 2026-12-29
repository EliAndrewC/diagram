The commands that commit in one tree take turns there, so that no commit is left where no branch or ref holds it

The turn is a lock on the tree's commits, a file in its git directory.

- `one_committer_at_a_time`: a filing (`make file-staged`, with `COMMITTED=1` or not), `make tick`'s commit and filing, `make ledger-owed
  COMMIT=`, the task lines `make tier-review DO=fixed` files, and `make arbiter-ruled` each hold the lock from before they read the
  tree's HEAD until they have moved it. A command new to commit in a tree where filings run takes it too.
- `lock_per_tree`: the lock is in the tree's own git directory, so a commit waits only on the commands of its own tree.
- `wait_bounded`: a command waits 300 s at most (`WAIT`, a GUESS). Past it, it commits nothing and is refused, the holder's command
  and pid named. Instead: run it again once the holder ends. No escape.
- `tool_commit_kept`: each of those tools but `make file-staged`, and `make task-add`, keeps its commit as a ref under
  `refs/karo/unfiled/` until `staging` holds it. A filing from the coordinator's tree files alone every one still kept, whether another
  commit stopped it or the tree was checked out off it. A ruling not filed exits 1. Instead: answer the stop named and file again, or
  drop an unwanted commit by the `git update-ref -d` the filing prints.
- `hand_commit_unheld`: a `git commit` made by hand, a session's or an agent's, takes no lock and is never refused for one. A filing
  that finds HEAD moved under it leaves the tree there and says so, and the next `make file-staged` files that commit.
- `left_commit_kept`: a checkout that takes the coordinator's tree or a paperwork tree off a commit by hand that `staging` lacks, by change,
  and no branch or other lasting ref holds, keeps it as a ref under `refs/karo/left/` and names it. Each later filing from the
  coordinator's tree or a paperwork tree names it again until `staging` holds it, and files none. Instead: `git cherry-pick` a wanted
  one and file, or drop it by the `git update-ref -d` printed. A `git reset` is not covered.
