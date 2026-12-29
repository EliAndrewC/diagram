Each tree compiled its own tools, so the machine spent its compiler on programs it already had, and calls stood in line for them.

- **`one_build_serves_all`**: most builds in the trees that stand at a commit made content some tree had built already.
  - The key is the content and not the commit, so an edited tree's build serves whoever next holds the same edit.
  - The key holds what the tool itself reads: of the lockfile and the manifest its own lines, and no test file or Markdown. Cargo's own list of
    what it read is what holds the key true. Where that list names a file the hash lacks, or a hashed file moved meanwhile, the build is run by
    its tree alone.
  - The lock on a build is taken with the compiler token, so nobody waits behind a call that only stands in line. Where the other build
    fails, the waiting call builds and prints its own errors. Why the wait is 30 minutes is not recorded; it is a GUESS.
- **`kept_by_last_use`**: a count is a stretch of time that shrinks as the day gets busier. The three numbers are fitted to one log of
  rebuilds, whose oldest had been unused for 6.9 hours with 61 other builds used since; 6 is the floor that would have lost no copy served.
- **`rebuilt_on_program_change`**: such a change gives the same program.
  - The list cargo writes of what it compiled decides. No list names all that a manifest, the lockfile, a cargo configuration, the toolchain
    file or a `build.rs` changes, so those always count. A file new to the program is brought in by a line of one that is on the list.
  - Only a test module that ends its file is left out: the same words further up could stand inside a string of the program.
  - Not caught: a changed line inside a string literal that itself opens with `//` reads as a comment, and waits for the next change.
  - Of `develop`'s 199 moves to 2026-12-29 15:47Z, 152 changed no tool source, and each cost a checkout, a slot and a run of cargo.
- **`kept_build_linked`**: a program is 77 MB, and was written by the linker, for the store and for the kept build. The store's copy stays
  one, since a later link may write to cargo's own file.
- **`none_built_ahead`**: a tip may move on before any call asks for its tools, and the first call's build then serves every tree. The line is
  drawn at `staging` because every call runs `develop`'s copy, so a refresh of that one is always asked for.
- **`builder_build_cheap`**: the `tool` profile is slow to build and fast to run, and a builder's own tool is run a few times. It lies where no
  other tree runs it. The tree's
  test builds have mostly compiled those crates in `dev` already. A map's engine id is its binary's, and a drawing program's run is the
  work, so those keep the `tool` profile.
- **`unchanged_tool_not_built`**: the GM, 2026-12-23: "Unless we are modifying the code for a tool itself, we do not rebuild the tool in a
  builder." A changed library is tried by its own tests, and at promotion. The launchers decide, since a setting exported in a script shows
  in no command. A suite told to judge the tree's own code, `KARO_SUITE_BUILD=own`, and `bench` are held to it too: with the tool unchanged they
  would try only a library, and a suite so run stamps nothing, so promotion judges it.
- **`hung_build_cut`**: the clock runs only while cargo does, on its compiler token, so a build that waits for a kept build, a slot or a
  token is not taken for a hung one. Looks are counted because a machine that stood still for a while did not look: by the clock, that
  while would count as a hang. A file written is the sign of work. No other tool's build has such a limit; why this one is the guard's
  alone is not recorded.
- **`build_ends_with_run`**: such a build is wanted by its run alone, and left behind it holds a place in the compiler line and then a token.
  Two minutes, because a builder's `make` is cut after about three and asked again: ended at once, each call would start at the back of the
  line. A hook's build has no run to end with and is left to finish, for the next call.
- **`hook_never_compiles`**: a build inside a hook holds the call for minutes. A few checks skipped at the start of a new container are the
  accepted price: the launcher exits 75, and a tree that builds its own tools starts one detached build, where no compile runs. A stale
  binary answers and starts no build, since the rule is for a tool that is not there.
- **`promotion_waits_for_no_build`**: hand-ins stood waiting while promotion waited for a compile that changed little of what it tests. The
  price is a snapshot judged by the tools of the `develop` before. Validation still waits because it compares builds.
- **`refresh_gives_way`**: its lock guards one checkout, so a waiter cannot build beside it. What it built is kept. Once in a row, or a
  develop that moves faster than a build ends would never get one.
- **`suite_waits_no_compile`**: about 50 suites call the tree's launchers (the head of `scripts/hooks/lib/suite-build.sh`, 2026-12-23), so
  an edit of a shell script stood in line to compile Rust it had not touched. A green got on other code says nothing of the tree's, so it is
  not kept. None is owed then: a hand-in asks for no suite's green, and promotion runs the suite. The tree's own is built unasked for work
  of its own on the program's code, and for the whole `make hooks-test`.
