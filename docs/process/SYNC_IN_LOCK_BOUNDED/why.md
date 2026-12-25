A push and a render hold the main checkout's lock while they work, and GitHub may not answer at all. A sync that waited for either
in full held whatever stood behind it: a prompt until its hook was killed at 60 s, or a new piece of work for minutes. What a
tree needs of a sync is its own base, which neither the lock nor the render gives it, so those are what is bounded or left behind.

- `checkout_follows_develop`: the GM and every session started in `/diagram` read its files, its maps and its CLAUDE.md, and main can stand
  days behind the work. Detached, because the tools move the branch `develop` by a swap that touches no checkout: one standing on the
  branch would read as full of changes at each move. The runner makes the move so that a promotion waits on neither a render nor the
  move, and since it looks at `develop` again after each drawing, a promotion that finds it running loses nothing. A spec-only filing
  that moves `develop` starts nothing; the next promotion, push or sync takes it along. The local `main` is still followed, as names
  in the shared repository read it.
- `checkout_moved_clean`: the render and the move share one lock, so no map is drawn from two commits. Work found in the checkout may be
  the only copy, so nothing is forced, and a held checkout still has its maps drawn at the commit it stands at.
- `no_lock_at_tip`: a landing's push has already brought the main checkout to `origin/main` when the next sync runs, and the lock
  is then most likely held by that landing's own render. The
  test is the two commits being the same one; a main checkout anywhere else needs the lock, since the refresh moves its files.
  The render runner is still started, which waits on nothing, so an earlier failed render is retried.
- `lock_wait_bounded`: the main checkout is what the GM browses and holds no work of the tree's, so a sync may leave it for the
  next one. The 30 s is a GUESS: the renders it was first set beside held the lock 17 to 28 s, and no source says why 30. It covers
  the wait alone, not the refresh once the lock is held. It bounds a `sync-in`; a push waits in full
  because the lock is what keeps two pushes, or a push and a render, from mixing. `mirror` waits in full too, and why is
  unexplained: the code says only that it refreshes under the same lock and fast-forward rule as every push. The NOTE is there because
  agents and hooks read the main checkout, and a stale one shows no sign of it.
  - The edit hook's sync has a shorter wait because the hook ends the whole sync at 25 s and then refuses the edit as standing on a
    stale base: its fetch (10 s) and its lock wait (5 s) must both end inside that, with room for the merge. The 5 s is a GUESS,
    past which 2 of 1,117 hook lock steps ran. A test holds the two waits and 10 s for the other steps within the 25. That 10 s is
    a GUESS: the other steps passed it in 25 of 1,118 hook runs, and such a run with both waits at their full length is ended at 25 s
    and its edit refused. The 25 s is `stale_base_synced_first`'s.
- `diverged_checkout_stops`: the main checkout is a mirror and nobody's workspace, so a commit GitHub's main lacks was made there by
  hand. The refresh reports it and repairs nothing, because the checkout's working tree may be the only copy of that work, and another
  session cannot know whose it is. It covers a checkout that has diverged and one merely ahead, which a fast-forward alone would pass
  as up to date. It is asked only where the checkout is refreshed, so a `sync-in` that gave up on the lock does not reach it.
- `render_detached`: a render holds the lock for the whole of its drawing, and the caller needs none of what it draws. One runner at
  a time, with a lock of its own (`.render-sync.running`), since a second would only wait for the first and find every map drawn;
  it draws again when main's tip moved under it, so the later sync that found it running loses nothing. A render that failed is
  tried again by the next push or `sync-in`. A tip moved between its
  last look and its end waits for the next push or `sync-in`. With no terminal to fail on, it writes its outcome to
  `.render-sync.status`, beside its output, `.render-sync.log`, both under `/diagram/.worktrees/`. The rule covers renders a sync or
  a push starts; one asked for by hand stays in the foreground, since its caller asked for the render itself.
- `push_refreshes_checkout`: `origin/main` moves here only by a push, so the push is where the checkout and its render can follow at
  once, and no reader has to ask GitHub to find out. It covers a landing's push (`done`) and the correctness tier's direct,
  alone and filings pushes (`mirror`); `sync-with-main.sh push` alone refreshes and starts no render: `done` has been the push and then
  the render since the script was written, and why the push by itself leaves the render out is unexplained, no source giving a reason.
  The next `sync-in`, `done` or `mirror` starts it. A
  `done` whose pull merged other work into its own files stops before the render and names `render-sync` to run once the gate is
  green. A push made outside these tools, a plain `git push` to main, is not covered: no tool of the project runs it, so none is there
  to refresh after it. It is met by the next landing's own fetch, or by a `sync-in` by hand.
- `prompt_syncs_nothing`: the sync at every prompt dated from when each session had a repository of its own that followed main. One
  coordinator's tree is left, which takes `develop` where it files and where it edits, so a prompt's sync held the GM's message for
  work nothing waited on. It covers the prompt alone; an edit still syncs first, by `stale_base_synced_first`.
- `hook_fetch_bounded`: an edit waits on this fetch, and GitHub's answer is not this project's to bound otherwise. The coordinator's
  tree under the staged tiers takes `develop`, a branch of the shared repository, so it has nothing to ask GitHub for. At any other
  setting that tree takes main, so it asks. The edit hook syncs no other tree. The `origin/main` at hand is what the last push here
  left, near enough to go on with. The 10 s is a GUESS, above every hook fetch that ended by itself but one (290 fetches, 0.26 s at
  the median). A fetch that fails at once is treated as one cut, with git's reason in the NOTE. A run by hand is not bounded: its
  caller asked for main as it stands and can end it.
- `hook_builds_no_gate`: the hook asks the gate where the trees are and whether a make runs, and an old binary answers those as well
  as a new one. Building one can wait behind every builder's compile, past any bound the hook has. With no binary the sync cannot
  learn which tree it runs in, so it stops, and the edit is refused as on a stale base. It covers each query the sync makes in the
  hook's run, those of the scripts it calls among them, and the hook's own before it. The render runner a sync starts is outside it:
  nothing waits on that, so it builds what it needs. A run by hand is outside it too, since its caller can wait or end it.
- `staged_tree_takes_develop`: the coordinator's tree files onto `staging`, and the tools and builders start from `develop`. A merge of
  main straight into it gives it commits `staging` lacks, and then `make file-staged` and the lane's handouts stop; main reaches
  it through `develop` instead, by the promotion's integrate step. The sync and the edit hook must agree on the base, or the hook
  refuses edits for commits the sync will never bring. It covers the coordinator's tree alone, because no other tree files onto
  `staging` this way. With no `develop` branch there is none to take: the sync takes main, and the hook judges nothing stale.
- `stale_base_synced_first`: work begun on old text is written against files that have since changed, and a step left to memory was
  skipped, so the hook runs it. The sync is a merge the hook can do itself, so it refuses only where that fails. The 25 s is a GUESS
  with no source giving its basis; past it the sync is ended and the edit refused. Uncommitted work marks a tree as mid-task, and a
  merge into it could disturb that work, so it is left alone. A merge under a running make would change the files it is reading, so
  that waits as well. Builders' trees are outside it: the pool sets each on its base when it is handed out. It reads the three editing
  tools, a subagent's calls as the session's own; a shell command that writes a file starts no sync, and why it stops there is
  unexplained. Where the base is main and the main checkout holds a commit `origin/main` lacks, the edit is refused with no sync,
  which could not mend it (`diverged_checkout_stops`).
- `settings_not_checked`: the settings live in one git config every tree shares and do not change between runs, so they are set once,
  where the container or a tree is made. They are asked for only by a run that stops, since a missing one may be why. A stopped
  `sync-in`, `push` or `done` asks for six, on the main checkout: `user.name`, `user.email`, `receive.denyCurrentBranch`,
  `merge.plan-review.driver`, `merge.plan.driver` and `remote.origin.url`. It asks only whether each has a value, not whether the value is right.
  `make git-settings` sets the first five; an origin that is not GitHub's address it reports and leaves, since that remote is the GM's.
