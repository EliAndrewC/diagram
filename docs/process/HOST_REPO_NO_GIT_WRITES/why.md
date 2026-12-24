`/host-l7r-repo` is the GM's own repository, mounted from their laptop, and they do all its git themselves. A commit made from here
appears on their machine as work they did not do.

- **`git_write_refused`**: the project's instructions said this for months with nothing checking it, so a guard does. It covers every
  git write and not the commit and the push alone, since those instructions left all of the GM's git to the GM. It reads what a
  session types in the Bash tool; a git write that a script or a make target runs inside is not read, and no source says why the
  line stands there. The gm-assistant repository lies under the same path and is a repository of its own, where sessions do commit; the
  guard refuses a git write there too, and no source says whether that was meant. Until a ruling settles it, a session of
  this repository refused there hands the wording over on an issue in gm-assistant, the route of
  `docs/process/GM_ASSISTANT_TREE_UNWRITTEN/` (`two_routes`) that needs no git write. `HOST_GIT_OK` with a reason would let the
  commit through, but no source says whether it is meant for one.
  - Fault of the code: some writes pass. The guard knows a fixed list of git's verbs, which lacks `pull`, `fetch`, `branch -D`,
    `update-ref`, `config`, `init`, `gc` and `worktree prune`. It misses the repository when it is named by `--git-dir`, by `GIT_DIR=`,
    in quotes, by `pushd`, by a `cd` on an earlier line or as the target of a push, and it misses a write after a lone `&`.
- **`read_only_passes`**: a session may need the history there for context, and reading changes nothing on the GM's machine.
  - Fault of the code: some harmless commands are refused, because a word of theirs is one of the listed verbs: `stash list`,
    `tag -l`, `merge-base`, `log --grep commit`. So is a commit in `/diagram` on the same line as an earlier `cd /host-l7r-repo`; run
    that commit as a command of its own.
- **`edits_pass`**: the workflow that took in the GM's notes wrote them into the setting notes there, and an edit is no git
  write. That workflow has since moved to gm-assistant, and the root `CLAUDE.md` now asks this repository's sessions to edit
  nothing under the path; no guard holds them to it for the whole path, and no ruling has made it part of this decision.
- **`misread_escape`**: the guard matches words, so some commands that only read are taken for writes. It cannot tell a misreading
  from a write, so it takes any reason of at least two words and eight characters, and refuses a shorter one as it refuses none.
  That floor is `docs/process/GUARD_ESCAPE_STATES_REASON/`'s (`reason_floor`), a ruling and not a measured value: it turns away `ok`
  and lets a true short reason such as `CI is down` through. Each use for a misreading points at a fault of the guard, so the reason
  says what was misread.
- **`git_read_alike`**: one guard holds both decisions and reads a command once for the two, so a spelling is git for both or for
  neither.
