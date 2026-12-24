Work starts from `develop`, so a guard that lags behind it refuses work by rules already mended. But a guard runs on every call of
every session, so a bad one can lock all of them out at once.

- **`guard_from_develop`: a fix reaches `develop` well before it reaches `main`**, and the wait is spent being refused. It stops at a
  hook's own call: a tree's test has to run the guard it is testing.
- **`shell_from_develop`: `main` can stand still for days**, and its scripts then run old rules beside `develop`'s guard. A shell ends
  on a syntax error with exit 2, which the harness reads as a block, so a broken copy could block every call. The launcher therefore
  runs the copy as a child that reports a pass as 80 and a block as 82, and takes any other exit for a break. The launcher has no such
  check before it, so it stays each tree's own: a broken one stops the sessions of that tree alone.
- **`crash_falls_back`: before it, a crashed guard let the call through unguarded.** The two exits left out are the guard's
  answers. A wrong block looks the same as a right one, so no wrapper can catch it; a hang is ended by the harness's own time limit,
  unguarded.
- **`failed_build_falls_back`: a failed build means that `develop`'s tip and its last good guard differ.** `main`'s is older and known to
  work. What it costs is that a long failure puts the older rules back in force.
