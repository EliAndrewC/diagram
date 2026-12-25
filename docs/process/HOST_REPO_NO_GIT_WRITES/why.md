`/host-l7r-repo` is the GM's own repository, mounted from their laptop, and they do all its git themselves. A commit made from here
appears on their machine as work they did not do.

- **`git_write_refused`**: the project's instructions said this for months with nothing checking it, so a guard does. It covers every
  git write and not the commit and the push alone, since those instructions left all of the GM's git to the GM. It reads what a
  session types in the Bash tool; a git write that a script or a make target runs inside is not read, and no source says why the
  line stands there. The guard works out the repository each git command lands in, from `cd`, `-C`, `--git-dir`, `GIT_DIR` and
  the command's variables, and asks git for a pushed remote's address. It passes a place it cannot work out, such as `-C $(...)`. It
  lists the forms that only read, so a git command nobody listed is refused, not let through.
  - The repositories beside the GM's under the same path are refused with it. `/host-l7r-repo/diagram` is `/diagram` by another name:
    this repository's own guards know it as `/diagram`, so its git goes by that path.
- **`gm_assistant_copy_passes`**: gm-assistant is a repository of its own where sessions do commit, and `two_routes` of
  `docs/process/GM_ASSISTANT_TREE_UNWRITTEN/` sends a session of this repository to commit in a separate copy of it. A copy
  with a `.git` directory of its own is a repository of its own. One made by `git worktree add` is not: `git branch -D`, `git config`
  or `git update-ref` run in it changes the main tree's repository, so only what changes the copy's own files, index and commit
  passes there.
- **`read_only_passes`**: a session may need the history there for context, and reading changes nothing on the GM's machine.
- **`edits_pass`**: the workflow that took in the GM's notes wrote them into the setting notes there, and an edit is no git
  write. That workflow has since moved to gm-assistant, and the root `CLAUDE.md` now asks this repository's sessions to edit
  nothing under the path; no guard holds them to it for the whole path, and no ruling has made it part of this decision.
- **`misread_escape`**: the guard lists the git commands it knows to read, so one that only reads and is not listed is taken for a write.
  It cannot tell a misreading from a write, so it takes any reason of at least two words and eight characters, and refuses a shorter
  one as it refuses none.
  That floor is `docs/process/GUARD_ESCAPE_STATES_REASON/`'s (`reason_floor`), a ruling and not a measured value: it turns away `ok`
  and lets a true short reason such as `CI is down` through. Each use for a misreading points at a fault of the guard, so the reason
  says what was misread.
- **`git_read_alike`**: one guard holds both decisions, and its tests ask each spelling of both, so a spelling is git for both or for
  neither.
