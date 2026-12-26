Work starts from `develop`, so a guard that lags behind it refuses work by rules already mended. But a guard runs on every call of
every session, so a bad one can lock all of them out at once.

- **`guard_from_develop`: a fix reaches `develop` well before it reaches `main`**, and the wait is spent being refused. One copy
  for everyone also spares the compile: a tree that builds its own waits minutes for a program that is already there.
  - A builder's tree (one under `.worktrees/` that bears no role's name, or one on a `task/` branch) has to run what it is testing, so it
    may build: for a command, subcommand or flag only its own code has, and for a suite, a print-fresh call or `bench` over an edit of
    that code. `tests/hooks/test-one-build.sh` lists the places that compile.
  - Promotion's check tree has no compile check to make: a failed build is met after it, by `failed_build_opens_repair`. Validation, before
    `main`, runs what was left.
  - The search and browser programs build after the refresh, so that no hook waits for them, and only where their own sources moved, since
    no other change alters them (commit `944009ba11`).
- **`shell_from_develop`: `main` can stand still for days**, and its scripts then run old rules beside `develop`'s guard. A shell ends
  on a syntax error with exit 2, which the harness reads as a block, so a broken copy could block every call. The launcher therefore
  runs the copy as a child that reports a pass as 80 and a block as 82, and takes any other exit for a break. The launcher has no such
  check before it, so it stays each tree's own: a broken one stops the sessions of that tree alone.
- **`crash_falls_back`: before it, a crashed guard let the call through unguarded.** The two exits left out are the guard's
  answers. A wrong block looks the same as a right one, so no wrapper can catch it; a hang is ended by the harness, unguarded, at the
  hook's `timeout` in `.claude/settings.json`: 600 s before a tool call, 60 s at the other events a guard answers. No source gives a
  reason for either.
  - The main checkout's copy is asked last. It stands still while validation is off, and a copy from before commit `49f94c5abc` compiles
    its own guard. One earlier build is asked and no more, so that a call that crashes them all waits for few.
- **`over_bound_passes`: the same input takes every copy as far.** On 2026-12-26 one command took a guard to 5.2 GB and then the copy asked
  in its place to 6.4 GB, and every container stalled on memory. The guard counts what it holds, rather than its shell setting
  `ulimit -v`, which every process the guard starts would inherit. The call passes, as where no guard stands, since a guard at fault that
  blocked could stop every session.
- **`failed_build_falls_back`: a build that fails says nothing against the one that passed before it.** What it costs is that a mended
  rule waits until `develop` builds again.
- **`failed_build_opens_repair`: a builder compiles only the tool whose own code it changes, and promotion none**, so a change that stops
  another crate from compiling is first met in `develop`'s refresh, and the build that goes on running would hide it.
  A build ended by the machine says nothing of the code.
