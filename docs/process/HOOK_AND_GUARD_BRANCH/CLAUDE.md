The guards that hooks run come from `develop`, with `main`'s own guard as the fallback

- `guard_from_develop`: a hook's call runs the guard built from `develop`'s tip, so a mended guard is in force once it is on
  `develop`. A session's own test of a guard, and a call with a build limit of its own, run their tree's build.
- `wrapper_from_main`: the script that starts the guard, `scripts/hooks/l7r-guard.sh`, and the launcher before it, stay `main`'s copy.
- `crash_falls_back`: where `develop`'s guard ends with any exit but 0, a pass, and 2, a block, `main`'s guard answers the same input.
  The crash goes to the guard log as `develop-crashed` and is said on stderr.
- `failed_build_falls_back`: while `develop`'s last build of the tools stands failed, `main`'s guard answers and `develop`'s is not asked.

**Not caught**: a `develop` guard that blocks wrongly, or one that hangs. Instead: revert the change on `develop`.

**Escape**: none; nothing here refuses a call.
