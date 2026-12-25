A sync of a tree waits a bounded time for the main checkout's lock and for GitHub; its render runs behind it.

The sync is `scripts/sync-with-main.sh`; the lock is `/diagram/.worktrees/.sync.lock`, which a push and a render also take. No
rule has an escape token.

- `checkout_follows_develop`: under the staged tiers the main checkout stands at `develop`'s commit, detached. Each promotion, each push
  the tools make to main and each `sync-in` starts the render runner, which moves it and draws its maps; a landing on main moves the
  local branch `main` alone. At any other setting it stands on `main`, at GitHub's.
- `checkout_moved_clean`: the runner moves it under the lock, so never while a render draws. It leaves the checkout as it stands where a
  tracked file is changed, a git command holds `index.lock`, or git refuses the move; `.render-sync.status` then says `HELD` and why, and
  the next sync or push says it. Clear what it names; the next promotion moves it.
- `no_lock_at_tip`: a `sync-in` that finds the main checkout at `origin/main` takes no lock and refreshes nothing. Under the
  staged tiers no `sync-in` takes it: the runner does.
- `lock_wait_bounded`: otherwise it waits for the lock at most `SYNC_LOCK_WAIT` (30 s, a GUESS), the edit hook's sync at most
  `SYNC_HOOK_LOCK_WAIT` (5 s, a GUESS). Past it the main checkout is left as it stands, a NOTE
  says so, and the tree still takes its base. Nothing to do. A push and `sync-with-main.sh mirror` wait in full.
- `diverged_checkout_stops`: a refresh that finds a commit in the main checkout that `origin/main` lacks
  (under the staged tiers, that neither `develop` nor `origin/main` holds) stops, naming the commit or
  the `git log` that lists it; a `sync-in` then merges nothing into the tree. The session that made the commit copies it into its own
  tree and commits it there, checks `git -C /diagram status --porcelain` for untracked files, then runs
  `git -C /diagram reset --hard origin/main` (staged: `git -C /diagram checkout --detach develop`); no other session resets it.
- `render_detached`: a `sync-in` or a push starts the render in one background runner and returns. To wait for
  one, run `scripts/sync-with-main.sh render-sync`.
- `push_refreshes_checkout`: every push the tools make to main then fast-forwards the main checkout and starts its render; under
  the staged tiers it starts the runner of `checkout_follows_develop`.
- `prompt_syncs_nothing`: a prompt starts no sync. The tree takes its base at an edit on a stale base, at `make file-staged` and at
  `scripts/sync-with-main.sh sync-in` by hand.
- `hook_fetch_bounded`: the edit hook's sync (`sync-in --hook`) asks GitHub nothing in the coordinator's tree under the staged
  tiers; at any other setting it asks once, for at most `SYNC_FETCH_SECS` (10 s, a GUESS), then goes on with the `origin/main` it
  has and says so. A `sync-in` by hand waits for GitHub in full and stops where the fetch fails.
- `hook_builds_no_gate`: the edit hook and its sync build no gate. A stale one answers as it is; with none built the sync stops and
  the edit is refused. Run `sync-in` by hand, which builds a stale or missing gate, then edit again.
- `staged_tree_takes_develop`: under the staged tiers (`hand-in-base` `staged`) the coordinator's tree takes `develop`'s tip and
  never GitHub's main; at any other setting it takes main, then `develop`. Every other tree takes main alone. The edit hook judges
  a tree stale against the same base.
- `stale_base_synced_first`: an `Edit`, `Write` or `NotebookEdit` in the coordinator's tree, clean but behind its base, first runs
  `sync-in --hook`, 25 s in all (`SYNC_BOUND_S`, a GUESS), and is refused where the tree still lacks the base. Run
  `scripts/sync-with-main.sh sync-in` by hand, settle what it stops on, then edit again. A merge conflict the refusal names is the
  promotion's to resolve; for a commit `origin/main` lacks, follow `diverged_checkout_stops`.
  A tree with uncommitted work is never synced or refused; under a running make or gate the edit goes on with a notice.
- `settings_not_checked`: a sync or a push checks no git setting; one that stops names each missing setting. `make git-settings` sets
  all but `remote.origin.url`, which is the GM's: where that one is missing, tell him.
