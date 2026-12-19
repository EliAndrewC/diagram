A builder's first closing checks took 14 to 30 minutes in a fresh worktree and about one in a reused one (measured 2026-11-26),
because cargo rebuilds everything a tree's build cache does not hold. The reuse had been written down as a rule and the
coordinating session still made each builder a worktree by hand, and deleted it with its cache after the landing. So the pool's
commands make, hand out and remove the trees, and a guard refuses the hand forms: nobody has to remember the rule.

- **`made_by_pool`: a tree made by hand is cold, and the pool does not know it.** The handout takes a free tree, whose cache is
  warm, before it makes one; a tree it must make it calls cold and builds the guard's binary in before handing it out. How many
  trees there may be is `MEASURED_MAX_BUILDERS`'s. The rule covers a path under the two directories the tooling makes trees in:
  `.worktrees/`, read where the registry names the coordinator's tree, and the directory trees stood in before it. A worktree
  anywhere else passes, and the refusal sends a measurement's scratch tree there; no source gives a reason for that line beyond
  the pool's trees being made in those two. The tools make trees there too - the landing's, the tooling landing's, the map
  review's - and theirs pass because git runs inside a program, where a hook reads only the command that started it. Their names
  are not what passes them: a hand command could take the name, so a hand `git worktree add` of the lane's tree is refused.
- **`removed_by_pool`: the tree and its cache are kept for the next builder.** A move is refused beside a removal because it
  chills the cache as a removal does: cargo's fingerprints hold the tree's absolute path, and after a tree and its cache were
  moved together the tool build took 66.5 s against 0.11 s (measured 2026-11-26). The registry says which trees are the pool's,
  never a name's shape, since the first three joined under the names they had. It is read whole: the lane's tree, the
  correctness tier's and the coordinator's are never handed to a builder, and are protected as a builder's is. Another tree's
  removal passes, as nothing warm is lost to a builder. `make builder-tree-drop` takes the tree, its cache and its registry line
  together and writes the reason to the pool's log; it refuses a tree a task holds, and the lane's or the correctness tier's
  while its runner is at work.
- **Where `removed_by_pool` stops.** It reads `git` and `rm` alone, and an `rm` by the paths it names: a file or a directory
  inside a pool tree or its cache passes, and so does a plain `mv` of either. The tests pin a file of the cache as passing; no
  source says why the line stands there. An `rm` of everything inside the cache, or an `mv`, leaves the next builder as cold as
  what is refused: a gap, filed to be closed.
- **How both read a command.** By where each write lands, its variables and `cd`s followed, and by the program's name however it
  is spelled - by its path, behind a backslash, quotes, `env`, `sudo`, `timeout` or `xargs` - since a tree made by
  `/usr/bin/git` is as cold. A `grep`, an `echo` or a commit message holding the words runs nothing and passes.
- **The escape** is for a tree the pool cannot serve: the refusal of a tree whose history main no longer shares prints a hand
  `git worktree add` already carrying it, since that tree is remade beside the old one and then adopted. `make
  builder-tree-drop`, not the escape, is the way to give a pool tree's disk back. The two-word, eight-character floor of its
  reason is `GUARD_ESCAPE_STATES_REASON`'s.
