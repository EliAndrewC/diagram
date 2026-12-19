A builder's first closing checks took 14 to 30 minutes in a fresh worktree and about one in a reused one (measured 2026-11-26),
because cargo rebuilds everything a tree's build cache does not hold. The reuse had been written down as a rule and the
coordinating session still made each builder a worktree by hand, and deleted it with its cache after the landing. So the pool's
commands make, hand out and remove the trees, and a guard refuses the hand forms.

- **`made_by_pool`: a tree made by hand is cold, and the pool does not know it.** The handout takes a free tree, whose cache is
  warm, before it makes one; a tree it must make it calls cold and builds the guard's binary in before handing it out. How many
  trees there may be is `MEASURED_MAX_BUILDERS`'s. The rule covers a path under the two directories the tooling makes trees in:
  `.worktrees/`, read where the registry names the coordinator's tree, and the directory trees stood in before it. A worktree
  anywhere else passes, and the refusal sends a measurement's scratch tree there; no source gives a reason for that line beyond
  the pool's trees being made in those two. The tools make trees there too - the landing's, the tooling landing's, the map
  review's - and theirs pass because git runs inside a program, where a hook reads only the command that started it. A hand
  `git worktree add` of one of them, the lane's included, is refused.
- **`removed_by_pool`: the tree and its cache are kept for the next builder.** A move is refused beside a removal because it
  chills the cache as a removal does: cargo's fingerprints hold the tree's absolute path, and after a tree and its cache were
  moved together the tool build took 66.5 s against 0.11 s (measured 2026-11-26). The registry says which trees are the
  pool's, never a name's shape, since the first three joined under the names they had. It is read whole: the lane's tree, the
  correctness tier's and the coordinator's are never handed to a builder, and are protected as a builder's is. Another tree's
  removal passes, as nothing warm is lost to a builder. `make builder-tree-drop` takes the tree, its cache and its registry
  line together and writes the reason to the pool's log; it refuses a tree a task holds, until the task's release; the lane's
  while the lane's runner lives or is restarting under its supervisor, or a batch of its log is open; and the correctness
  tier's while that tier's runner lives or is restarting. The coordinator's it always refuses, as held, and the release that
  refusal names is refused too, the coordinator's word being reserved; no source gives a reason for the drop having no way to
  take it.
- **A free tree past the builder count goes by the tool.** Its cache serves no builder the count allows, and it fills the disk
  every gate needs: on 2026-12-19 a landing batch stopped at the disk floor, 14.0 GB free of the 15 asked, with 55 GB of cache in
  three free trees, two of which were then dropped by hand, leaving 43 GB free. So each time a tree comes free, and before a
  runner of the lane or the correctness tier stops at that floor, the pool drops every tree past its count (the count `make
  builders-set` records, `L7R_BUILDER_POOL` over it, trees taken in the registry's order) that is free, has no uncommitted path,
  stands at a commit `staging` or `develop` holds, and has no process or launched builder in it, the longest idle first. The
  reason is written to the pool's log, and the runner asks the floor again. The price is a cold tree for the next builder that
  needs one past the count, a repair's or a fix-up's, 14 to 30 minutes of its first checks.
- **The other removal: the layout migration's rollback.** `make layout-restore STEP=trees` undoes `make layout-move
  STEP=trees`: it removes the trees that move made (the coordinator's, `b1` to `b6`, the check's, the lane's, the review's and
  the pages'), their build caches and their registry entries, warm or not, since it puts back the layout from before them (463
  plan, step 7's rollback). It takes no reason, and writes to the lane's log, not the pool's. It removes nothing at all while
  one of those entries is held, one of those trees holds an uncommitted path, or the registry names the coordinator's tree; so
  it removes nothing once the cutover has run, until that is undone. It is no way to give a tree's disk back: that is the drop.
- **Where `removed_by_pool` stops.** It reads `git` and `rm` alone, and an `rm` by the paths it names: a file or a directory
  inside a pool tree or its cache passes, and so does a plain `mv` of either. The tests pin a file of the cache as passing; no
  source says why the line stands there. An `rm` of everything inside the cache, or an `mv`, leaves the next builder as cold as
  what is refused: a gap, filed to be closed.
- **How both read a command.** By where each write lands, its variables and `cd`s followed, and by the program's name, read by
  its path, past a leading backslash, quotes or `VAR=value` words, and behind a wrapper with its options (`env`, `sudo`,
  `timeout`, `xargs` and the others of `rust/guard/shared/base/src/spelled.rs`), since a tree made by `/usr/bin/git` is as cold.
  Two spellings pass, each an accepted limit. A name the shell builds (`$GIT`, `g\it`, `$(which git)`) passes because reading
  it means running the shell; it was used 0 times in the 71,565 Bash calls of 2026-11-20 to 11-27. A program a shell runs from
  its string (`sh -c 'git ...'`) passes because the walk would have to unquote the string and walk it where that shell stands;
  it was used once with git in those calls, a probe under `/tmp`. A `grep`, an `echo` or a commit message holding the words
  runs nothing and passes.
- **The escape**, under `made_by_pool`, is for a tree the pool cannot serve: the refusal of a tree whose history main no
  longer shares prints a hand `git worktree add` already carrying it, since that tree is remade beside the old one and then
  adopted. Under `removed_by_pool` it passes a hand `rm`, `git worktree remove` or `move` too, but no source gives a case for
  one: that same refusal retires the old tree by `make builder-tree-drop`, which, not the escape, is the way to give a pool
  tree's disk back. The two-word, eight-character floor of its reason is `GUARD_ESCAPE_STATES_REASON`'s.
