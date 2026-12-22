A push and a render hold the main checkout's lock while they work, and GitHub may not answer at all. A sync that waited for either
in full held whatever stood behind it: a prompt until its hook was killed at 60 s, or a new piece of work for minutes. What a
tree needs of a sync is its own base, which neither the lock nor the render gives it, so those are what is bounded or left behind.

- `no_lock_at_tip`: a landing's push has already brought the main checkout to `origin/main` when the next sync runs, and the lock
  is then most likely held by that landing's own render. One `sync-in` by hand waited about 3 min so, with nothing to refresh. The
  test is the two commits being the same one; a main checkout anywhere else needs the lock, since the refresh moves its files.
  The render runner is still started, which waits on nothing, so an earlier failed render is retried.
- `lock_wait_bounded`: the main checkout is what the GM browses and holds no work of the tree's, so a sync may leave it for the
  next one. The 30 s is a GUESS: the renders it was first set beside held the lock 17 to 28 s, and no source says why 30. It covers
  the wait alone, not the refresh once the lock is held. It bounds a `sync-in`, by hand or by the hook; a push waits in full
  because the lock is what keeps two pushes, or a push and a render, from mixing. The NOTE is there because a checkout once stood
  about 8 hours behind main with nothing said. A checkout that cannot fast-forward, a commit made in it by hand, is no wait:
  the sync stops and names the commit.
  - The edit hook gives its whole sync 25 s, under the 30, so there the hook's bound falls first: the sync is ended and the edit
    refused as standing on a stale base, its message naming the `sync-in` to run by hand. No source weighs the two together;
    `history.md` names the task filed for it. The 25 s is the edit hook's (`rust/guard/upkeep/src/guards/clone_sync_hooks.rs`), held by no
    decision yet.
- `render_detached`: a render holds the lock for the whole of its drawing, and the caller needs none of what it draws. One runner at
  a time, with a lock of its own (`.render-sync.running`), since a second would only wait for the first and find every map drawn;
  it draws again when main's tip moved under it, so the later sync that found it running loses nothing. A tip moved between its
  last look and its end waits for the next push or `sync-in`. With no terminal to fail on, it writes its outcome to
  `.render-sync.status`, beside its output, `.render-sync.log`, both under `/diagram/.worktrees/`. The rule covers renders a sync or
  a push starts; one asked for by hand stays in the foreground, since its caller asked for the render itself.
- `push_refreshes_checkout`: `origin/main` moves here only by a push, so the push is where the checkout and its render can follow at
  once, and no reader has to ask GitHub to find out. It covers a landing's push (`done`) and the correctness tier's direct,
  alone and filings pushes (`mirror`); `sync-with-main.sh push` alone refreshes and starts no render. A
  `done` whose pull merged other work into its own files stops before the render and names `render-sync` to run once the gate is
  green. A push made outside these
  tools is met by the next landing's own fetch, or by a `sync-in` by hand.
- `prompt_syncs_nothing`: the sync at every prompt dated from when each session had a repository of its own that followed main. One
  coordinator's tree is left, which takes `develop` where it files and where it edits, so a prompt's sync held the GM's message for
  work nothing waited on. It covers the prompt alone; an edit on a stale base still syncs first, because what is written there would be
  written on old text.
- `hook_fetch_bounded`: an edit waits on this fetch, and GitHub's answer is not this project's to bound otherwise. The coordinator's
  tree under the staged tiers takes `develop`, a branch of the shared repository, so it has nothing to ask GitHub for. Another tree
  takes main, so it asks; the `origin/main` at hand is what the last push here left, near enough to go on with. The 10 s is a GUESS,
  above every hook fetch that ended by itself but one (290 fetches, 0.26 s at the median). A fetch that fails at once is treated as
  one cut, with git's reason in the NOTE. A run by hand is not bounded: its caller asked for main as it stands and can end it.
- `settings_not_checked`: the settings live in one git config every tree shares and do not change between runs, so they are set once,
  where the container or a tree is made. They are asked for only by a run that stops, since a missing one may be why.
