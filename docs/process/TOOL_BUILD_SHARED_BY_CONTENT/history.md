## A hook's query compiles nothing (2026-12-17, 489 T01)

- **Weighed**: a hook's gate query compiling a missing tool in its call, as it had, against skipping its check. In a fresh container one such
  hook compiled from 18:27:57Z until it was cancelled at 18:33:50Z.
- **Rejected**: four guards refusing where the gate could not answer, as they had: the GM's words, in 489's `request.md`, are to skip.
- **Taken**: `hook_never_compiles`, with one detached build. Answers RN-025 with `hook_never_compiles`.
- **Reopens**: a check skipped this way outside the start of a container.

## One build for every tree (2026-12-20, 497 T90)

- **Weighed**: sharing by commit, which held for two of the programs, against sharing by content for all. Of 147 builds of a night in trees
  at a commit, 115 made content already built
  (`docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-20/497-t90-tool-store/results.md`).
- **Taken**: `one_build_serves_all`, on the GM's words in 497's `request.md`. A build under way is waited for.
- **Rejected**: the lock taken before the compiler token: a build queued for its token then held up another tree's build of the same tool
  (497 T90's plan section, seen in the live lock's holder).
- **Reopens**: a tool that behaves otherwise than its own tree's build, or a build of a key whose kept build was neither removed nor failed.

## The lockfile hashed for what a tool reads of it (2026-12-22, 501 T97)

- **Weighed**: the lockfile and the manifest hashed whole, or without other crates' lines.
- **Rejected**: whole: any crate's new dependency gave every tool a new key. For the search program, 32 commits of a week made 29 keys, and
  make 3 without those lines (measured 2026-12-22, 501 T97's plan section, its part 3).
- **Taken**: the narrower key, in `one_build_serves_all`.
- **Reopens**: as 497 T90's entry.

## Kept by last use (2026-12-23, 501 T19)

- **Weighed**: the newest 12 of a program, as it was; a larger count; or an age with a floor and a ceiling. The count had removed 32 builds
  asked for again within 3.44 days, 4,073 s of compiling. Every figure here is from
  `docs/process/TOOL_BUILD_SHARED_BY_CONTENT/measurements/2026-12-23/501-t19-tool-keep/results.md`.
- **Rejected**: a count of 48: it avoids 27 of the 32, at 10.3 GB. A count of 73 avoids all, at 14.1 GB.
- **Rejected**: every build used within a day: it avoids all 32, at 17.5 GB, for which the disk had no room.
- **Taken**: `kept_by_last_use`, which avoids all 32 at 7.8 GB. Its three values are GUESSES fitted to those 32.
- **Reopens**: rebuilds of a key the store had removed past 5% of the last 200 landed tasks, each rebuild taken as a task of its own and so
  a bound, or the store past 12 GB (each a GUESS).

## Comments build nothing (2026-12-23, 516 T51)

- **Weighed**: each move of the tools' sources built, or one of comments alone let pass. On a day of comment tidying every batch had all three
  tools built, three at once for 17 to 20 minutes (commit `6c186ae760`).
- **Taken**: the first half of `rebuilt_on_program_change`. The GM's words are in 516 T51's task line.
- **Reopens**: a program that differs from the kept one it was taken for.

## A suite takes a kept build (2026-12-23, 516)

- **Weighed**: a suite building the tools of the tree it stands in, or running kept ones. Three suites of a shell edit stood over 12 minutes
  each in line for a compiler token on 2026-12-23 (the message of commit `5cbba42282`).
- **Taken**: `suite_waits_no_compile`, by hand on the GM's word as commit `5cbba42282` has it; no task records it.
- **Reopens**: a suite green on a kept build that hid a red of the tree's own code.

## A builder's own build is the cheap one (2026-12-23)

- **Weighed**: the `tool` profile or the `dev` profile, for the few tools a builder's tree still compiles.
- **Taken**: `builder_build_cheap`. The GM's words stand in `docs/process/audits/build-slot/part-8.md`; no feature or task records them.
- **Reopens**: more than 5% of the last 200 landed tasks whose builder waited over 10 minutes in all on tool builds of its own (each a GUESS).

## Nothing built ahead (2026-12-23)

- **Weighed**: the shared builds of `staging`'s tools, made as its tip moved since 495 T36 and 501 T73, against none.
- **Rejected**: keeping them: on 2026-12-23 they compiled for 527 minutes and saved `develop`'s builds 137 to 309, and 29 of 89 tips were never
  used (`docs/process/audits/build-slot/part-8.md`, "Staging's tools are built when a tree runs one").
- **Rejected**: one shared build of `staging`'s made on demand: `one_build_serves_all` already hands a tree's build to the next.
- **Taken**: `none_built_ahead`, by hand on the GM's word as `docs/process/audits/build-slot/part-8.md` has it.
- **Reopens**: `develop`'s refresh shown to hold work up.

## Compared by what cargo compiled (2026-12-24, 526 T12)

- **Weighed**: test files left out by name, or every file cargo did not list. Of 120 builds after a move of the tools' sources, 24 changed no
  program, 10 of them past what comments explain (a replay of the build log, 526 T12's plan section; its task line's 31 of 96 is an
  earlier count).
- **Weighed**: of the test items inside a file cargo did list, none left out, every one, or the module that ends the file. One of the 24 was
  such a module.
- **Rejected**: by name: a name does not say what cargo compiles.
- **Rejected**: every test item: lines alone do not say where one ends.
- **Taken**: cargo's list and the closing test module, in `rebuilt_on_program_change`.
- **Reopens**: as 516 T51's entry.

## The refresh gives way (2026-12-22, 502 T38, its rule written by 528 T06)

- **Weighed**: a lane runner waiting for a refresh's lock to its end, or the refresh ending for it.
- **Rejected**: the wait: promotion's runner stood 981.9 s behind the refresh of a commit that develop had already left.
- **Taken**: `refresh_gives_way`.
- **Reopens**: develop's tools left unbuilt while refreshes keep giving way.
- **Measurements**: `measurements/2026-12-25/502-t52-tool-wait/results.md` (502 T52) - in the day after, no wait found behind a commit `develop` had left;
  two of over 400 s behind the build of the commit wanted. The wait from a promotion to the next snapshot got no shorter.

## Promotion waits for no build (2026-12-24)

- **Weighed**: promotion waiting for `develop`'s refresh, or going on with the kept build. It had stood 21.8 minutes in the 24 hours to
  2026-12-24T18:23Z, 20.6 of them with a hand-in waiting (`docs/process/audits/build-slot/part-8.md`).
- **Rejected**: builds made ahead brought back to shorten the wait, for the reason of the entry "Nothing built ahead".
- **Taken**: `promotion_waits_for_no_build`. The GM's words stand in `specs/503-top-level-tidy/rulings-2026-12-24.md`, "Promotion does
  not wait on the tool builds"; no task records the choice.
- **Reopens**: a wrong promotion laid to the older tools.

## An ident of its own (2026-12-25, 528 T48)

- **Weighed**: which decision owns when a tool is compiled and who waits for it: `HOOK_AND_GUARD_BRANCH`, `SYNC_IN_LOCK_BOUNDED`,
  `COMPILER_RUNS_SUPERVISED`, or an ident of its own.
- **Rejected**: `HOOK_AND_GUARD_BRANCH`: it says whose copy a call runs, for the sake of rules that reach every session soon. The same copy
  could be compiled twice or waited for with that unchanged.
- **Rejected**: `SYNC_IN_LOCK_BOUNDED` for `hook_never_compiles`: it states this for the edit hook's sync alone, to bound that hook's time.
- **Rejected**: `COMPILER_RUNS_SUPERVISED`: it governs a compile that runs, and not whether one is needed.
- **Taken**: this ident, its rules as the code and its sources have them; no behavior changed. The one repair a failed refresh opens went to
  `HOOK_AND_GUARD_BRANCH`, whose fallback is what would hide the failure.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-12-14Z/` - of 6,946 asks since 2026-12-20, 3,969 were served, 197 waited for another tree's build
    and 2,547 built. 32 built a key the store had held, all by 2026-12-22, the day before `kept_by_last_use`; none since. The store stood at
    3.9 GB.
- **Reopens**: a rule on when a tool is compiled found in the code that this card does not hold.

## A build is cut only where it hangs (2026-12-25, 527 T73)

- **Weighed**: a longer limit; a limit on cargo's run alone; or a limit on the time it writes nothing. From 03:00Z to 06:10Z that day 13 of
  32 guard builds in builders' trees were cut at 10 minutes, 160 of 236 minutes.
- **Rejected**: a longer limit: the GM's rule RN-257, a limit is not raised to fit a slow command.
- **Rejected**: cargo's run alone: a build on one token of a busy machine is slow and not hung.
- **Rejected**: CPU used as the sign of work: a compiler that loops would hold its token for ever.
- **Taken**: `hung_build_cut`, the 10 minutes unchanged.
- **Reopens**: a build cut while it worked, or a hung one that held a token past the limit.

## A build ends with the run it was made for (2026-12-25, 527 T01)

- **Weighed**: no build for a suite in a builder's tree; a build ended with its run at once; or one ended a while after. On 2026-12-24 522 T33's
  build still waited for a compiler token 22 minutes after its run was dead.
- **Rejected**: no build: it is made only for a tree's own work on the guard, which the suite is to try and no kept build holds.
- **Rejected**: at once: a call cut and made again would lose its place in the compiler line every time.
- **Rejected**: ending only a build that still waits: one that compiles holds a token for nobody. A link broken by the cut is healed by the
  wrapper.
- **Taken**: `build_ends_with_run`, two minutes; `hung_build_cut` says so.
- **Reopens**: a run made again that found its build ended, or a guard build seen past two minutes after its run.

## A builder's own program is made from its tests' build (2026-12-25, S134)

- **Weighed**: a test the builder names, run over the real tree; or the area's small program, built with the features the tests are. 524 T71
  waited 693 s for a whole gate, to run one check. Its area's program took 331 s, 26 crates compiled again for the tests' `testkit` feature;
  with that feature on, 15 s and 4 units (observed 2026-12-25, method: the builds' rows in the event log).
- **Rejected**: the named test: `make rust-test` hands a test no delta, keeps its green and shows none of its output.
- **Taken**: `builder_build_cheap`, the setting `L7R_GATE_OWN_BUILD=1` unchanged. A program so built is told from a test at run time.
- **Reopens**: a builder's own program that judged otherwise than the shared build of the same code.

## A builder's own guard is made from its tests' build too (2026-12-25, S160)

- **Weighed**: the guard's cheap build as it was, which compiled its whole family again without the tests' `test-env` feature: 20 crates in most
  such builds, median 262 s (observed 2026-12-25, method: the `tool-build` rows of the builders' trees in the event log); or the way S134 took.
- **Rejected**: `test-env` off in the tests: a test's variables would be the process's, and tests running side by side would race on them.
- **Taken**: `builder_build_cheap` for the guard as for the gate's programs. The guard's `main` says it is a program, `rust/guard/shared/base/src/env.rs`.
- **Reopens**: a builder's own guard that judged otherwise than the shared build of the same code.

## A tool the task has not changed is not built (2026-12-25, S1591)

- **Weighed**: the setting that builds the tree's own tool given to any call, as it was, or only to a task that changed the tool. In eight hours
  of 2026-12-25 builders built a tool their task had not changed 52 times, 37 minutes, and the launcher's own line named the setting to them.
- **Rejected**: a refusal in the hook alone: a script that exports the setting shows no command to it. The setting taken away: a builder who
  changes a tool must be able to run it.
- **Taken**: `unchanged_tool_not_built` in both launchers, with the typed setting refused by `EVERYTHING_RUNS_THROUGH_MAKE.own_build_refused`.
- **Reopens**: a build so counted, or a kept build that misled a builder whose change lay in a library.

## A build with a reason is not said (2026-12-25, S1771)

- **Weighed**: the watchdog saying every build of an unchanged tool, as it did, or only one its builder gave no reason for. On 2026-12-25 it
  woke the session for a guard S1736 had built to time a changed library, `OWN_BUILD_OK=` naming that.
- **Rejected**: such builds left out of the count too: nobody would see a reason given out of habit.
- **Taken**: `unchanged_tool_not_built`: the build's row holds the reason, and `make tool-builds` gives those builds a table by day, task and
  reason. The row is written by the kept gate, since the old one a builder's tree still held filed it under no task.
- **Reopens**: many such builds in a day, or a reason that names no need of the tree's own tool.

## A build's stillness is counted in looks (2026-12-25, S1799)

- **Weighed**: the time since the last file written, read from the clock, as it was; a longer limit in the test that went red; or the looks
  that saw nothing written. At load 130 a watcher that looks every 0.1 s went 2.2 s between two looks, and a build that writes every 0.2 s
  went 2.8 s between two writes (observed 2026-12-25, method: 252 runs of the suite's slow build, the times of its files and of the looks).
- **Rejected**: the longer limit: a paused machine outlasts any.
- **Taken**: `hung_build_cut` counts looks; the watch of `build_ends_with_run` does too. Both limits are unchanged.
- **Reopens**: a build cut while it worked, or a hung one kept long past its limit because each look was slow.

## A needless build is filed and wakes nobody (2026-12-26, S1828)

- **Weighed**: the session woken to find the cause and file it, as it was 5 times in the week to 2026-12-26, or the task filed at once.
- **Taken**: `unchanged_tool_not_built`: the task is filed with the builds named, since to find the cause is the task's own work.
- **Reopens**: such builds going on for days while their task stands open.

## A make command gives way to the own build asked (2026-12-28, S1921)

- **Weighed**: the setting that names develop's tools left out by the make commands where the caller asks for the tree's own build, or the
  launcher taking the own build of the two. On 2026-12-26 503 T80, which had changed the program behind `make agent-sync`, got develop's
  copy with the setting and without.
- **Rejected**: the launcher: a lane runner's calls and the hand-in carry the same setting and are to compile nothing whatever is exported.
- **Taken**: `unchanged_tool_not_built`, unchanged: the command names no copy, and the launcher rules on the own build as on any call.
- **Reopens**: an own build so made for a task that changed no tool.

## A move that changes no tool runs no build (2026-12-29, S2854)

- **Weighed**: a further attempt after 516 T51 and 526 T12, not enough because both left sources that did not move at
  all to the build, trusting the store to serve it. The store did not: `git_tests.rs`, a program's module, bears a test file's name, so the key left it
  out and l7r-gate was `unkept` in 646 of the refresh's 735 asks in the day to 2026-12-29 15:43Z.
- **Taken**: `rebuilt_on_program_change` takes such a move over too, and `kept_build_linked`. The key (`one_build_serves_all`) holds a file with a
  test's name where a program's module names it with no `#[cfg(test)]`.
- **Rejected**: the file renamed: the next one so named would do the same. Every `*_tests.rs` in the key: each edit of a test would build the tools.
- **Rejected**: incremental compiling off, which writes most: a rebuild took 77 s of processor against 9 (S2067). Its folder moved to the
  external drive instead (`BUILD_CACHE_OUTLIVES_CONTAINER.tool_targets_outside`).
- **Reopens**: `unkept` on more than 5% of a day's refresh asks (a GUESS), or a kept program that changed under its name.
