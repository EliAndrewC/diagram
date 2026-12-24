The guards that hooks run, and the scripts that start them, come from `develop`, with `main`'s own as the fallback

- `guard_from_develop`: a hook's call runs the guard built from `develop`'s tip, so a mended guard is in force once it is on
  `develop`. A session's own test of a guard, and a call with a build limit of its own, run their tree's build.
- `shell_from_develop`: the scripts a hook runs, and the files its guard reads, are the copy kept with that build once it has parsed
  and passed a call of every event. Where the copy is missing or breaks, `main`'s answers, then the tree's own. The launcher alone,
  `scripts/hooks/l7r-hook`, is the session's own tree's.
- `crash_falls_back`: where `develop`'s guard ends with any exit but 0, a pass, and 2, a block, `main`'s guard answers the same input.
  The crash goes to the guard log as `develop-crashed` and is said on stderr.
- `failed_build_falls_back`: while `develop`'s last build of the tools stands failed, `main`'s guard answers and `develop`'s is not asked.

**Not caught**: a `develop` guard that blocks wrongly, or one that hangs. Instead: revert the change on `develop`.

**Escape**: none; nothing here refuses a call.
