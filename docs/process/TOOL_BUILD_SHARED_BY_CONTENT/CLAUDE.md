A tool is compiled once for each content, every tree takes that build, and a call with one to run waits for no compile

Which copy a call runs is `HOOK_AND_GUARD_BRANCH`'s to say; this is when one is compiled, and who waits for it.

- `one_build_serves_all`: a finished tool is kept under a hash of what it was built from. A launcher in any tree copies it, or waits for the
  tree compiling that content (30 minutes at most, a GUESS), before it compiles.
- `kept_by_last_use`: a program's kept builds go once unused for 8 hours, but never its newest 6, and always those past its newest 64 (all
  three GUESSES). `echo '6 8 64' > ~/.cache/l7r-tools/store/keep` sets them for every tree, with no commit.
- `rebuilt_on_program_change`: a change of comments or blank lines, of a file cargo did not compile the tools from, or of the test module that
  ends a file takes the kept build over. So does a commit that changes none of the tools' sources.
- `kept_build_linked`: what a new kept build has in common with one there, its programs and unmoved scripts, is a hard link to it. Nothing
  writes such a file in place: a new one is put there and renamed.
- `none_built_ahead`: no tool is built for `staging`'s tip before a call asks for one. `develop`'s are refreshed as it moves.
- `builder_build_cheap`: where a builder's tree does compile a tool, it is the `dev` profile, kept in no store. A gate verb compiles its area's
  program alone, and that and the guard are made from the crates the tree's tests compiled. The drawing programs keep the `tool` profile.
- `unchanged_tool_not_built`: a builder's tree compiles no tool whose own code its task has not changed, a hook suite's guard among them: a kept
  build runs, and an own build typed or exported is passed over. The libraries a tool is built from are not its own code. A build made
  all the same is counted by `make tool-builds` and found by the coordinator's watchdog, for which a task is filed or noted, waking nobody
  (`COORDINATOR_KEPT_AWAKE.filing_wakes_nobody`); one its builder gave a reason for is counted apart, with its task and reason, and not filed.
- `hung_build_cut`: a build of the guard that is still wanted is ended only where it hangs: its cargo has written no file for
  10 minutes (a GUESS), told by looks 15 s apart and not by the clock. The next call builds again.
- `build_ends_with_run`: a build of the guard made for a run of the hook suites ends two minutes (a GUESS) after that run is gone, waiting or
  compiling, unless a run made again, or any other call, has asked for it.
- `hook_never_compiles`: a gate query made inside a hook runs the binary there is, stale or not. With none, that check is skipped.
- `promotion_waits_for_no_build`: promotion's runner tests with the kept build and takes `develop`'s new one between two batches; it waits
  only where none is kept. Validation's runner waits for the new one.
- `refresh_gives_way`: a refresh of develop's tools ends at its next crate where it keeps a lane runner waiting, or where develop has moved to
  other tool sources; the second, once in a row.
- `suite_waits_no_compile`: a shell hook suite runs a kept build, and stamps no green where that is other code than the tree's.
  `KARO_SUITE_BUILD=own` before the command builds the tree's own, for a suite that must judge this tree's code now, where a
  builder's task changed that tool.

**Escape**: `OWN_BUILD_OK="<reason>"` before the command opens `unchanged_tool_not_built`. The other rules refuse nothing.
