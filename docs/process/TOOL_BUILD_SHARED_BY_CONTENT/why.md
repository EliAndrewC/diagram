Each tree compiled its own tools, so the machine spent its compiler on programs it already had, and calls stood in line for them.

- **`one_build_serves_all`**: most builds in the trees that stand at a commit made content some tree had built already.
  - The key is the content and not the commit, so an edited tree's build serves whoever next holds the same edit.
  - Another crate's new dependency moves the lockfile and changes nothing in the tool, so its lines are left out. Cargo's own list of what it
    read is what holds the key true; a build it cannot vouch for is run by its tree alone.
  - The lock on a build is taken with the compiler token, so nobody waits behind a call that only stands in line. Where the other build
    fails, the waiting call builds and prints its own errors. Why the wait is 30 minutes is not recorded; it is a GUESS.
- **`kept_by_last_use`**: a count is a stretch of time that shrinks as the day gets busier. The three numbers are fitted to one log of
  rebuilds, whose oldest had been unused for 6.9 hours with 61 other builds used since; 6 is the floor that would have lost no copy served.
- **`rebuilt_on_program_change`**: such a change gives the same program.
  - A name does not say what cargo compiles, so the list cargo writes decides. No list names what a manifest or a `build.rs` changes, so those
    always count. A file new to the program is brought in by a line of one that is on the list.
  - Only a test module that ends its file is left out: the same words further up could stand inside a string of the program.
- **`none_built_ahead`**: the builds made as `staging` moved cost more compile minutes than they saved, and a third were never used.
- **`builder_build_cheap`**: the `tool` profile is slow to build and fast to run, and a builder's own tool is run a few times. The tree's
  test builds have mostly compiled those crates in `dev` already. A map's engine id is its binary's, and a drawing program's run is the
  work, so those keep the `tool` profile.
- **`hung_build_cut`**: one clock over the waits and the compile together cut builds that had only stood in line, and the next call began the
  cut crate again. A file written is the sign of work, since a compiler that loops uses CPU for ever.
- **`hook_never_compiles`**: a build inside a hook holds the call for minutes. A few checks skipped at the start of a new container are the
  accepted price. A stale binary answers and starts no build, since the rule is for a tool that is not there.
- **`promotion_waits_for_no_build`**: hand-ins stood waiting while promotion waited for a compile that changed little of what it tests. The
  price is a snapshot judged by the tools of the `develop` before. Validation still waits because it compares builds.
- **`refresh_gives_way`**: its lock guards one checkout, so a waiter cannot build beside it. Once in a row, or a develop that moves faster than a
  build ends would never get one.
- **`suite_waits_no_compile`**: about 50 suites call the tree's launchers, so an edit of a shell script stood in line to compile Rust it had
  not touched. A green got on other code says nothing of the tree's, so it is not kept.
