A tool is compiled once for each content, every tree takes that build, and a call with one to run waits for no compile

Which copy a call runs is `HOOK_AND_GUARD_BRANCH`'s to say; this is when one is compiled, and who waits for it.

- `one_build_serves_all`: a finished tool is kept under a hash of what it was built from, and a launcher in any tree copies it, or waits
  for the tree compiling that content (30 minutes at most, a GUESS), before it compiles. Test files, Markdown and other crates' lines of the
  lockfile and manifest are not hashed. A build is not kept where cargo read a file the hash lacks, or a hashed file moved meanwhile.
- `kept_by_last_use`: a program's kept builds go once unused for 8 hours, but never its newest 6, and always those past its newest 64 (all
  three GUESSES). `echo '6 8 64' > ~/.cache/l7r-tools/store/keep` sets them for every tree, with no commit.
- `rebuilt_on_program_change`: a change of `//` comments or blank lines, of a file cargo did not compile the kept tools from, or of the
  test module that ends a file, takes the kept build over. A manifest, the lockfile, a cargo configuration, the toolchain file and a
  `build.rs` always count.
- `none_built_ahead`: no tool is built for `staging`'s tip before a call asks for one.
- `builder_build_cheap`: where a builder's tree does compile a tool, it is the `dev` profile, in a place no store keeps and no other tree
  runs. The drawing programs keep the `tool` profile.
- `hung_build_cut`: a build of the guard is ended only where it hangs: its cargo runs, on its compiler token, and has written no file for
  10 minutes (a GUESS). Its waits for a kept build, a slot or a token are not counted. The next call builds again.
- `hook_never_compiles`: a gate query made inside a hook runs the binary there is, stale or not. With none, the launcher exits 75 and the
  guard skips that check; a tree that builds its own tools starts one detached build, where no compile runs.
- `promotion_waits_for_no_build`: promotion's runner tests with the kept build and takes `develop`'s new one between two batches; it waits
  only where none is kept. Validation's runner waits for the new one.
- `refresh_gives_way`: a refresh of develop's tools ends at its next crate, what it built kept, where a lane runner waits and it stands in
  the way, or where develop has moved to other tool sources; the second, once in a row.
- `suite_waits_no_compile`: a shell hook suite runs a kept build, and then stamps no green if that is other code than the tree's. The tree's
  own is built for work of its own on the program's code, for the whole `make hooks-test`, and with `L7R_SUITE_BUILD=own`.

**Not caught**: a changed line inside a string literal that itself opens with `//` reads as a comment, and waits for the next change.

**Escape**: none; nothing here refuses a call.
