Work starts from `develop`, so a guard that lags behind it refuses work by rules already mended. But a guard runs on every call of
every session, so a bad one can lock all of them out at once.

- **`guard_from_develop`: a fix reaches `develop` well before it reaches `main`**, and the wait is spent being refused. One copy
  for everyone also spares the compile: a tree that builds its own waits minutes for a program that is already there. A tree whose work
  is the tool's own code has to run what it is testing, so it may build.
- **`shell_from_develop`: `main` can stand still for days**, and its scripts then run old rules beside `develop`'s guard. A shell ends
  on a syntax error with exit 2, which the harness reads as a block, so a broken copy could block every call. The launcher therefore
  runs the copy as a child that reports a pass as 80 and a block as 82, and takes any other exit for a break. The launcher has no such
  check before it, so it stays each tree's own: a broken one stops the sessions of that tree alone.
- **`crash_falls_back`: before it, a crashed guard let the call through unguarded.** The two exits left out are the guard's
  answers. A wrong block looks the same as a right one, so no wrapper can catch it; a hang is ended by the harness's own time limit,
  unguarded.
- **`failed_build_falls_back`: a build that fails says nothing against the one that passed before it.** What it costs is that a mended
  rule waits until `develop` builds again.
- **`failed_build_opens_repair`: builders and promotion compile no tool**, so a change that stops another crate from compiling is first
  met in `develop`'s refresh, and the build that goes on running would hide it. A build ended by the machine says nothing of the code.
