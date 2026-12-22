A sync of a tree waits a bounded time for the main checkout's lock and for GitHub; its render runs behind it.

The sync is `scripts/sync-with-main.sh`; the lock is `/diagram/.worktrees/.sync.lock`, which a push and a render also take. No
rule has an escape token.

- `no_lock_at_tip`: a `sync-in` that finds the main checkout at `origin/main` takes no lock and refreshes nothing.
- `lock_wait_bounded`: otherwise it waits at most `SYNC_LOCK_WAIT` (30 s, a GUESS) for the lock. Past it the main checkout is left
  as it stands, a NOTE names both commits, and the tree still takes its base. Nothing to do: the next push or `sync-in` refreshes.
  At an edit the hook's own 25 s (a GUESS, no source giving its basis) falls first: the edit is refused; run
  `scripts/sync-with-main.sh sync-in` by hand.
  A push and `sync-with-main.sh mirror` wait in full.
- `diverged_checkout_stops`: a refresh that finds a commit in the main checkout that `origin/main` lacks stops, naming the commit or
  the `git log` that lists it; a `sync-in` then merges nothing into the tree. The session that made the commit copies it into its own
  tree and commits it there, checks `git -C /diagram status --porcelain` for untracked files, then runs
  `git -C /diagram reset --hard origin/main`; no other session resets it.
- `render_detached`: a `sync-in` or a push starts the render in one background runner and returns. The runner draws again until
  main's tip holds still; a failed render is said and tried again by the next push or `sync-in`. To wait for one, run
  `scripts/sync-with-main.sh render-sync`.
- `push_refreshes_checkout`: every push the tools make to main then fast-forwards the main checkout and starts its render
  (`sync-with-main.sh push`, a landing's first half run by itself, starts none).
- `prompt_syncs_nothing`: a prompt starts no sync. The tree takes its base at an edit on a stale base, at `make file-staged` and at
  `scripts/sync-with-main.sh sync-in` by hand.
- `hook_fetch_bounded`: the edit hook's sync (`sync-in --hook`) asks GitHub nothing in the coordinator's tree under the staged
  tiers; in any other it asks once, for at most `SYNC_FETCH_SECS` (10 s, a GUESS), then goes on with the `origin/main` it has and
  says so. A `sync-in` by hand waits for GitHub in full and stops where the fetch fails.
- `settings_not_checked`: a sync or a push checks no git setting; one that stops names each missing setting and `make git-settings`.
