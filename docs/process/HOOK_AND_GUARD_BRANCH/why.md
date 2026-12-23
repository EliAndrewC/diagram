Work starts from `develop`, so a guard that lags behind it refuses work by rules already mended. But a guard runs on every call of
every session, so a bad one can lock all of them out at once.

- **`guard_from_develop`: a fix reaches `develop` well before it reaches `main`**, and the wait is spent being refused. It stops at a
  hook's own call: a tree's test has to run the guard it is testing.
- **`wrapper_from_main`: the wrapper is the fallback, so it cannot come from what it guards against.** A syntax error in it ends with
  exit 2, bash's own code for one, which the harness reads as a block on every call.
- **`crash_falls_back`: before it, a crashed guard let the call through unguarded.** The two exits left out are the guard's
  answers. A wrong block looks the same as a right one, so no wrapper can catch it; a hang is ended by the harness's own time limit,
  unguarded.
- **`failed_build_falls_back`: a failed build means that `develop`'s tip and its last good guard differ.** `main`'s is older and known to
  work. What it costs is that a long failure puts the older rules back in force.
