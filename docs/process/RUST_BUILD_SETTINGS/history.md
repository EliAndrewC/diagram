## Clippy's two sets denied (2026-11-07, `specs/444-work-budget-program/request.md`, "Every check, sorted"; 449 T001)

- **Weighed**: a Rust tool for each Python check, sorted in that table; for the linter, clippy's `all` and `pedantic`, warnings refused. The
  source records no other set of lints weighed.
- **Taken**: `few_lints_allowed`'s two denied sets, one for one with the Python linter.
- **Reopens**: the GM's word.

## The tools' own profile (2026-11-11, 449 T95)

- **Weighed**: cargo's release profile, the dev profile, or a profile of the tools' own with incremental compilation, each timed.
- **Rejected**: cargo's release profile, as it stands or made incremental itself: both for what `why.md` says under `tools_incremental`.
- **Rejected**: the dev profile: it rebuilt more slowly, 2.7 to 6.0 s, and compiled the guard twice.
- **Rejected**: opt-level 1, 0.3 to 0.5 s off a rebuild for heavy commands 30 to 60% slower; `lto = "off"`, no faster to build and 15 to
  40% slower to run; `codegen-units = 256`, which incremental compilation already sets.
- **Taken**: `tools_incremental`. The bench's figures, these among them, are in 449 T95's plan section.
- **Reopens**: a one-line edit's rebuild of a tool back over the 8 s it took at best before.

## The linker, and less debug information (2026-11-11, 449 T96; 2026-11-25, 451 T246)

- **Weighed**: the system's linker or `rust-lld`; full debug information, line tables alone, or none.
- **Rejected**: the system's linker, for the times `why.md` gives under `linked_by_lld` (449 T96's plan section).
- **Rejected**: full debug information: one gate crate's test program was 136 MB with it (`rust/Cargo.toml`'s comment on `[profile.dev]`).
- **Rejected**: line tables, taken by 449 T96 to keep a panic's place and the coverage report: 451 T246 found neither needs them. The same
  comment holds both the reason and the finding.
- **Taken**: `linked_by_lld` and `no_debug_info`.
- **Reopens**: a toolchain that links with `rust-lld` by itself; a debugger or a backtrace coming into use here.

## One feature set a library (2026-11-26, 451 T325; 2026-12-20, 497 T06)

- **Weighed**: the sets made one in the manifests, by features named on the test call, by the whole family named in every call, by the test
  helpers always compiled, or by cargo's own unification (451 T325's plan section, T325-D1, which holds each reason and figure here).
- **Rejected**: features named on the call: cargo refuses one for a crate reached only through another, 20 of the 41 pairs found.
- **Rejected**: the whole family named in every call: a builder's check of one crate would build all 28 crates' tests.
- **Rejected**: the helpers always compiled: the tools would carry the tests' seams.
- **Rejected**: cargo's own unification: the stable toolchain does not have it.
- **Taken**: `one_feature_set`, for our own crates by 451 T325 and for outside libraries by 497 T06, after 489 T47 found by hand the split
  no check had seen.
- **Reopens**: workspace feature unification in the stable toolchain.

## Two lints that read documentation comments (2026-12-15, 477 T580)

- **Weighed**: `missing_errors_doc` and `missing_panics_doc` denied or allowed once every comment is a plain `//`.
- **Rejected**: denied: they were red at 807 and 20 places, on every crate (`rust/Cargo.toml`'s comment on the two; commit 3f5af6b4d7).
- **Taken**: both allowed, in `few_lints_allowed`.
- **Reopens**: documentation comments coming back.

## Our own crates unoptimized (2026-12-17, 477 T691)

- **Weighed**: opt-level 0, 1 or 2 for the workspace's crates, in the trials of 477 T655 and 477 T661.
- **Rejected**: 2 everywhere, set on 2026-11-07 for the map crates (444 T34): the process crates paid for it at each clean build.
- **Rejected**: 1: it cut the crates' compile time by 3% (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/rust-compile-time/results.md`, 477 T655's).
- **Taken**: `own_crates_unoptimized`, the map crates its one exception then.
- **Reopens**: 489 T49, open: the crates the guard shares with the gate at 2, on the figures of 477 T735. It names `l7r_shared`, which
  494 T40 has split since. Also a crate whose tests take twice as long at 0, a GUESS, by a trial of both.

## The guard's crates back at 2 (2026-12-17, 477 T691's repair r595, commit ef5b787fbb)

- **Weighed**: the guard at 0 with its test or that test's one-second budget changed, the guard alone at 2, or `l7r_shared` at 2 with it.
- **Rejected**: the test or its budget changed: the budget is the GM's (477 T648).
- **Rejected**: `l7r_shared` at 2 too: the guard alone was enough, and it would give back part of the build time saved.
- **Taken**: the guard's exception in `own_crates_unoptimized`. The crates split from it by 494 T41, 501 T46 and 501 T94 kept the entry.
- **Reopens**: the budget test red under load at 2, for which the repair's report names `l7r_shared` at 2 as the next step.

## Two pedantic lints allowed (2026-12-17, 477 T680)

- **Weighed**: `similar_names` and `case_sensitive_file_extension_comparisons` allowed, or kept and mended by hand.
- **Rejected**: kept, for `why.md`'s reason. The task left the choice to the session.
- **Taken**: both allowed, in `few_lints_allowed`, as a deliberate departure from the pedantic set.
- **Reopens**: a fault that either lint would have caught.

## The template library unoptimized (2026-12-23, 502 T02)

- **Weighed**: `minijinja` at 2, as every outside library, or at 0, in `[profile.dev]` and `[profile.tool]` both.
- **Rejected**: 2: 67 s to compile against 35 s, and 148 s of processor against 30 s (2026-12-22, one scratch crate at load 80;
  `rust/Cargo.toml`'s comment on the library).
- **Taken**: 0, in `own_crates_unoptimized` and `tools_incremental`. A render's own time was not measured.
- **Reopens**: a second use of the library, or a status line slow to draw. No source names a trigger.

## An ident of its own (2026-12-25, 528 T09)

- **Weighed**: an ident for each of the survey's three findings, one for all, or a standing ident: `GUARD_CRATE_NOT_DEPENDED_ON`,
  `COMPILER_RUNS_SUPERVISED` and `CHECKS_RERUN_ONLY_WHAT_CHANGED`.
- **Rejected**: one each: they share one rule and one reason, a setting of the workspace kept or dropped on its measured cost.
- **Rejected**: the standing three: they decide which crate may name the guard, how a running compiler is watched, and when a check runs
  again. None decides what a compile is asked to do, and none would be weighed again if a setting moved.
- **Taken**: this ident, with `no_debug_info`, `tools_incremental` and `linked_by_lld`, which the same files carry, beside the findings'
  three. No behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-15-27Z/` - the settings as the card has them, one linker line, and no crate's lint table differing:
    69 crates take the workspace's and 21 hold a table of their own with the same words.
- **Reopens**: a build setting found in these files that the card does not hold.

## A program is told from a test at run time (2026-12-25, S134)

- **Weighed**: `cfg(not(... testkit ...))` for what a program alone does, as five sources had it; or a flag the program's `main` sets.
- **Rejected**: the `cfg`: a builder's own program is now built with the tests' features, and would have read no delta base.
- **Taken**: the flag, `rust/gate/crates/core/src/program.rs`; `one_feature_set`'s scan refuses the `cfg` elsewhere.
- **Reopens**: a program of the gate that must be built without the tests' features.

## The guard is told from a test at run time as well (2026-12-25, S160)

- **Weighed**: `cfg(not(... test-env ...))`, as two sources of the guard's shared crates had it; or a flag the guard's `main` sets.
- **Rejected**: the `cfg`: a builder's own guard is now built with `test-env` on, and would have read none of the process's environment.
- **Taken**: the flag, `rust/guard/shared/base/src/env.rs`; `one_feature_set`'s scan refuses the `cfg` elsewhere, for either feature.
- **Reopens**: a program on the guard's shared crates that must be built without the tests' features.

## A task's first build shares other trees' compiles, on trial (2026-12-25, S1527)

- **Weighed**: sccache's compiles run by its server, or by the wrapper cargo starts; one server for all trees, or one a run; the cache for
  every build, or a task's first.
- **Rejected**: the server's compiles: they kept to the build's tokens too, but would be no descendant of cargo's.
- **Rejected**: one server for all: its counts mix the trees', and the hit share decides the trial.
- **Rejected**: every build: later ones save about what they lose
  (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s158-shared-cache/results.md`).
- **Taken**: `first_build_shared`. The tokens and the stop were measured first: `docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-25/standalone-s1527-shared-build/results.md`.
- **Reopens**: S1572's day of hits; at 19% or less it is taken out.

## A feature held apart is refused outside its family, and a second build is said (2026-12-25, S1628)

- **Weighed**: the scan alone, which let off the crate that had the feature with those that lacked it; the scan with a line of the run; or
  a red of the run where a library is built twice.
- **Rejected**: the scan alone: it reads manifests only, and is asked by `make static`, after a batch has paid.
- **Rejected**: a red: the build is right and only dear, and it would stop a batch for a manifest that is not its own.
- **Taken**: both halves, in `one_feature_set`. The rows: 39 own builds in 11 runs, 83 minutes, from 15:36Z to 21:02Z
  on 2026-12-25. In the day and a half before, 64 in 60 runs, 190 minutes, 53 of them `rust/guard/command_rules`, whose manifest
  lacked a line the scan asked for.
- **Rejected**: a hunt for what is left: `review_ledger` and `held_git` each compile one package more after a
  joined build, 5 to 21 s a time; the line will say which (S1652).
- **Reopens**: a `BUILT TWICE` line on a batch whose manifests the scan finds clean.

## A split is asked of the change that makes it (2026-12-25, S1648)

- **Weighed**: the scan asked in a builder's checks, at the hand-in, at promotion, or left to `make static`.
- **Rejected**: `make static` alone: 3 of the 123 commits that changed a manifest from 2026-12-18 to 2026-12-25 split a library, and
  all three reached `develop` and stood there 19.4, 16.8 and 5.2 hours (the rule asked of each commit against its parent).
  The third stood because the scan itself let it off until S1628, so asked here on that day it would have passed; the first two would not.
- **Rejected**: promotion: it compiles the batch, and a red there ejects a change whose mend is one line.
- **Rejected**: the hand-in: it confirms a green and asks nothing of its own (`CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in`).
- **Rejected**: every split refused there, as `make static` refuses it: one on `develop` would stop each builder who touches a manifest.
- **Rejected**: the scan of outside libraries beside it: it asks `cargo metadata` offline, which fails on a dependency not yet fetched
  and may write the lock file, and none of the three splits was an outside library's.
- **Taken**: `one_feature_set` asked in `make builder-checks`, only where a manifest changed.
- **Weighed**: its cost. The reader who adopted the step made it 6.4 minutes a day over all builders where its row says 5: about 149 runs on 2026-12-24
  whose work changed a manifest, not the 100 guessed.
- **Reopens**: a split of an outside library that reaches `develop`; the step past 10 minutes a day, or a month in which it refuses
  nothing (both the reader's): it then moves to promotion, reported and ejecting nothing.

## The guard's outside libraries are judged as well (2026-12-25, S1652)

- **Weighed**: one line in the manifest of the crate seen to build twice; or the scan judging the guard's family too.
- **Rejected**: the line alone: the manifests here have no split. The two `held_git` rows came from a tree not handed in (S164), whose
  crates below the base reach `memchr` without its `default`, and the scan passed over the guard.
- **Taken**: the scan judges the gate and the guard, each within itself, in `one_feature_set`; and the gate's programs, which a run joins
  with it and the scan had passed over as well. The eight `review_ledger` rows were the end of the split S1628 mended: an earlier
  crate's own build had compiled the rest of the chain, so only `review_worlds` was left to it. In the first whole run after that mend
  no gate or guard crate built twice.
- **Reopens**: a `BUILT TWICE` line on a guard crate whose manifests the scan finds clean.

## Every tree's libraries are written with one path (2026-12-25, S1572)

- **Weighed**: the cache taken out, at 1.1% served; or the path mended, by a flag in `.cargo/config.toml`, a wrapper named there, or a wrapper
  the checks' own cargo calls are given.
- **Rejected**: out at once: the cause was found, and a replay of the later 22 of 43 first builds with it mended gave 33%, against 19%.
- **Rejected**: the flag: it differs by tree, and cargo reads flags as settings. **Rejected**: the wrapper in the config: every build of every
  copy of the tree would need its file, the lane's and the tools' among them, for no gain there.
- **Taken**: `first_build_shared`: the wrapper, in trees a task holds; their older libraries are compiled again once.
- **Reopens**: S1811's reading of real builds; at 19% or less it is taken out.

## The guard's shared crates have no test feature (2026-12-26, S1867)

- **Weighed**: `test-env` on for every crate's tests; or no feature, a test told from a program at run time.
- **Rejected**: the feature on everywhere: a line in each of 69 manifests outside the guard, and 29 programs that would each have to say they are programs or
  read an empty environment.
- **Rejected**: the gate's tests left on the process's environment: that needs a list of whose tests are whose, and a session's exports
  would go on reaching them.
- **Taken**: `one_feature_set`, its held-apart rows (`APART`) and the refusal of the feature outside the guard (S1628) gone with the
  feature. A test was known by its file, `deps/<crate>-<hash>`; since S1123 a program is what its `main` says is one,
  and the scan refuses a silent one.
- **Reopens**: a test that reads what the session exported, or a program that reads an empty environment.

## The guard joins the coverage build of the other families (2026-12-26, S1869)

- **Weighed**: the guard's coverage in a directory of its own, or in the one browser, embed, gate and `mode_a` share. It stood apart for the
  test feature that S1867 took out.
- **Weighed**: the compiles, by cargo's own list of what each build compiles (`--unit-graph`, nothing built). Over every
  guard and gate crate, 253 compiles apart and 210 joined; over one crate of each, 117 and 78. The 43 and 39 saved are the shared crates and the outside libraries, whose
  features are the same in both families. Not timed.
- **Rejected**: the scan of outside libraries judging the guard and the gate together: no split between them has been seen, and one would
  cost those compiles again and break nothing.
- **Rejected**: waiting until `embed` and `mode_a` match too. They turn on more features in five outside libraries, so a run that
  covers one of them beside the guard compiles the guard's crates in a second form, as it already did the gate's.
- **Taken**: the guard named in `JOINED_DEFAULT` (`cover.rs`); no rule changes. `L7R_COVER_JOINED` still sets any family apart.
- **Reopens**: a coverage build short of memory, or an outside library whose features differ between the guard and the gate.

## The costliest guard crate unoptimized (2026-12-26, S1594)

- **Weighed**: `l7r_guard_command_rules`, the crate that cost most to compile on 2026-12-25, at 0 or at 2, or cut in two.
- **Rejected**: 2: 115 to 145 s of processor to compile it from nothing against 18, for a suite about a second cheaper. The entry stood for the
  Stop's one second, and none of its guards runs at a Stop. The trial of 2026-12-23 priced all eight crates on a tree that keeps its build;
  the event logs show this one built for 40 s or more once in 3.4 test steps.
- **Rejected**: a cut: `l7r_guard` alone builds on it and uses all of it (`CRATE_SPLIT_BY_ITS_USERS.users_not_lines`).
- **Taken**: 0, in `own_crates_unoptimized`. The other seven are S1906's: some hold the Stop's guards, whose test by hand reads a test build.
- **Measurements**: `measurements/2026-12-26/command-rules-opt-level-0/results.md`.
- **Reopens**: its suite over twice its time at 2, or a guard of the Stop's put in it.

## The guard's other seven crates unoptimized (2026-12-26, S1906)

- **Weighed**: each of the seven at 0 or at 2, and what then becomes of the test of the Stop's one second, which read a test build.
- **Rejected**: 2: 1,185 s of processor to compile the seven from nothing against 170, for suites of 50 s against 57. One was built from
  nothing for every 7 test steps, and none of the seven has a suite so much dearer at 0 that it should stand apart.
- **Rejected**: the Stop's crates kept at 2 for that test: the second is a claim of the shipped guard, which the test now asks
  (`STOP_HOOKS_TIME_BUDGET.stop_under_a_second`).
- **Taken**: 0, in `own_crates_unoptimized`; no crate of the guard's is an exception any more.
- **Measurements**: `measurements/2026-12-26/guard-crates-opt-level-0/results.md`.
- **Reopens**: a guard suite over twice its time at 2, or a test that must time a guard in its own build.

## Promotion fills the compiler cache, and every build of a task reads it (2026-12-26, S1947)

- **Weighed**: the files other trees happen to hold copied into a tree; the cache fed by more builds as they come; or the cache filled on
  purpose, by a build of its own as `develop` moves or by promotion before it does.
- **Rejected**: copying: 4% of compile minutes saved, 6% at most, since nobody had built the base's libraries whole
  (`measurements/2026-12-26/standalone-s1947-filled-cache/results.md`).
- **Rejected**: more builds feeding it: 14% of library time served against 6%, by a replay, because promotion compiles the crate that moved and
  not all that is built on it.
- **Rejected**: each tree compiled ahead at its handout, tried from 2026-11-26 and taken out on 2026-12-23 (`POOL_TREE_PREWARMED`). It ran only on spare
  compiler places, which a busy machine seldom has: 14 of 155 built anything, and 2 of 1,126 test builds were found warm at a handout. The fill is part of
  promotion's own run, on its places, so `develop` waits for it; and it is one compile for all trees, not one in each.
- **Rejected**: a build of its own after the move: trees are handed out in between, and it would compile what promotion just had.
- **Rejected**: a task's own crates looked for as well, for `why.md`'s reason. This is what S1527 turned "every build" down for.
- **Taken**: `unchanged_from_cache`, in place of S1527's rule for a task's first build. That promotion takes longer for it is the GM's ruling, in S1947's file.
- **Taken**: S1572's one path in every compile of such a tree. It had been left out of a crate built alone, a lint and a builder's own tool, so 17 to 74% of
  the libraries six trees had compiled since still held a tree's path.
- **Taken**: a builder's own build of a tool reads the cache as its tests do; and cargo's words of its own call are out of the key.
- **Measurements**: `measurements/2026-12-26/standalone-s1947-filled-cache/results.md`.
- **Reopens**: S1811's reading of a day of builds: 19% or less served, or promotion's slowest tenth longer by a half (a GUESS: the
  fill is reckoned to add about a third, 4.5 minutes on 13.6).
