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
  Answers RN-202 with `own_crates_unoptimized`.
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

## The cache's start is read off a file (2026-12-26, S1259)

- **Weighed**: how promotion's fill tells a library compiled past the cache from one it put there: the library's file time against its
  server's start. The start came from the clock, and a file's time is the kernel's tick, 0.6 ms behind it in the test that shows it, so a
  library written at once read as older and the fill counted one too few: a test of it failed now and then.
- **Taken**: `unchanged_from_cache` stands as it is; the start is the time of the server's own directory, so both times come from one clock.
- **Rejected**: a slack added to the comparison, as `docs/process/audits/file-clock-slack.md` has for log lines' stamps, which no file dates: here one does.
- **Reopens**: a library of the fill's own read as older than its server again.

## The cache is kept to 20 GiB and drops by last use (2026-12-26, S2033)

- **Weighed**: a further attempt after S1527, S1572 and S1947, not enough because each mended what the cache could serve and none how long it keeps it: it drops an
  entry by its age, whoever reads it, and 10 GiB held 21 hours. Nothing had been lost yet, and all that stood on `develop` was served from 19:42Z on.
- **Rejected**: a larger limit alone: a library that never changes would still go, only later.
- **Rejected**: promotion filling what `cargo check` compiles: about 790 s of units to save 305 s in the same four hours.
- **Rejected**: `staging`'s tip compiled ahead for the trees that start there: the first tree to ask does it, and the others are served, as `POOL_TREE_PREWARMED` found of
  compiling ahead.
- **Taken**: `unchanged_from_cache` with a limit of its own, and promotion giving each entry the time it was last read before the cache looks.
- **Measurements**: `measurements/2026-12-26/standalone-s2033-cache-misses/results.md`.
- **Reopens**: a library on `develop` missed by a tree whose code has this, or less than 20 GB free on the cache's disk.

## Promotion asks again for what the cache may have dropped (2026-12-26, S2045)

- **Weighed**: how promotion knows that a library still stands in the cache. It went by a book of its own, which says what went in and not what is there. The cache
  cannot be asked for a crate by name: only a log names one, and with a log on the compile is the server's (S2005).
- **Rejected**: such a library only counted as not standing: the line would be true, and every builder's tree would still compile it.
- **Rejected**: every library asked for at each promotion: 108 of them, and what is built on them, for the few that are old.
- **Taken**: `unchanged_from_cache` stands as it is. The cache drops what was read longest ago, so a library last asked for before its oldest entry may be gone:
  its file is taken away, and cargo's next compile asks. In a cache nine tenths full (a GUESS) that is done two hours ahead of its turn (a GUESS), for
  a server that began before the asking still drops by the older times.
- **Measurements**: `measurements/2026-12-26/standalone-s2045-asked-again/results.md`.
- **Reopens**: a library on `develop` missed by a tree while promotion's line counts all as standing, or a promotion that asks again for most of the libraries
  more than once a day.

## A library compiled over kept state stays as it is (2026-12-26, S2067)

- **Weighed**: why promotion compiled 799 crates again at a text it had built before. It read no cache till S1947; since then 11 libraries were truly missed in
  four hours, 1.1 minutes. The compiler's kept state (`-C incremental`) writes one text in more than one file, and those bytes are in the key of all built on it.
- **Rejected**: the wrapper taking `-C incremental` out where the cache is asked. The libraries then came back the same 3 times of 3, against 1 of 3, but a rebuild took
  77 s of processor time against 9 s.
- **Taken**: `unchanged_from_cache` stands as it is.
- **Measurements**: `measurements/2026-12-26/standalone-s2067-kept-state/results.md`.
- **Reopens**: promotion missing at a text it had stored itself for more than 10 minutes in a day (a GUESS), or a compiler that writes the same bytes over its kept state.

## A tree gives up its own copy of a library the cache has (2026-12-27, S2118)

- **Weighed**: a further attempt after 451 T316, S1516, S1527, S1572, S1947, S2033, S2045 and S2067, not enough because none looked at a tree that an earlier task had used: S2033 saw 16
  libraries missed under another key and did not find what differed, and S2067 found that kept state writes one text in more than one file but looked at promotion's misses
  alone, 1.1 minutes in four hours. In the builders' trees that cause cost 682 s in 16.5 hours, since a task's own copy stayed there for every task after it.
- **Rejected**: a task's own crates compiled without kept state, so that their bytes are the cache's: 77 s of processor time a rebuild against 9 s (S2067).
- **Rejected**: every library the task does not change given up as a task begins, noted or not: one the cache has not is then compiled again, with all built on it.
- **Rejected**: promotion's files copied into the tree: `BUILDER_TREES_FROM_POOL` turned that down (S1516), and the cache serves the same bytes.
- **Taken**: `unchanged_from_cache`: promotion's fill notes the text of each library that stands in the cache, and as a task's run begins a library compiled past the cache that
  the task does not change is taken away where such a note stands. Each is given up once.
- **Measurements**: `measurements/2026-12-27/standalone-s2118-own-copies/results.md`.
- **Reopens**: 60 s or more a day on a noted copy, by its `replay.js`, or `moved-s` higher than before it.

## The guard's crates stay unoptimized, read over 36 hours (2026-12-27, S1917)

- **Weighed**: the eight crates back at 2, if their suites lost more processor time than their builds saved.
- **Rejected**: 2: builds from nothing saved some 315 minutes of processor time in 36.5 hours; the suites cost 7 more, 139 by the dearest trial.
  The guard is 4 to 6% of the pool trees' compile seconds, where it was 21%.
- **Taken**: `own_crates_unoptimized` stands as it is.
- **Measurements**: `measurements/2026-12-27/standalone-s1917-guard-at-0/results.md`.
- **Reopens**: guard crates compiled from nothing less than once in nine suite runs (once in 3.2 now), or a guard suite over twice its time at 2.

## The shared compiler cache's trial is closed: it stays (2026-12-27, S1811)

- **Weighed**: the cache kept, or taken out with its fill at 19% or less served, by a day of real builds after the first fill.
- **Taken**: `unchanged_from_cache` stands as it is. 78% of the unchanged libraries tasks asked for were served, 5,407 of 6,928. Promotion's slowest tenth is from 10.5
  minutes with the fill, 10.7 before it.
- **Measurements**: `measurements/2026-12-27/standalone-s1811-share-served/results.md`.
- **Reopens**: 19% or less served over a day, by its `served.py`.

## Promotion notes every library that stands, by its own file (2026-12-27, S2215)

- **Weighed**: a further attempt after S1947, S1259, S2045 and S2118, not enough because their tests' cargo named a library otherwise than the real one, and
  only a filling run kept the book: 35 to 66 of 108 libraries stood for hours.
- **Taken**: `unchanged_from_cache`: a library stands by the wrapper's mark, not by a book only a filling run wrote, and is named by its file in `deps`, not by
  cargo's link: 13 of 108 were noted, and 505 of 555 own copies in builders' trees never given up.
- **Rejected**: a build of `staging` for the cache, which S2034 found to cost four times its gain.
- **Measurements**: `measurements/2026-12-27/standalone-s2215-fill-short/results.md`.
- **Reopens**: 50 own copies or more never noted, by its `copies.py`.

## A crate compiles in the lock's entries it uses, not the lock (2026-12-27, S2217)

- **Weighed**: a first attempt at this cause; S2118 mended another part of `moved-s` and named the lock's share as due. The lock kept compiled in; left out
  of the plan index's stamp; or only `fancy_regex`'s entries compiled in, from a file.
- **Rejected**: the lock kept: `l7r_gate_plan` read seven packages of it, yet each change of it built that crate and those on it again, past the cache:
  14 builds from 2026-12-26, 1,361 compiler seconds.
- **Rejected**: left out of the stamp: a new regex engine could digest otherwise and read an index the old one wrote.
- **Taken**: `unchanged_from_cache` stands; `digests/pinned.txt` holds the entries, and a test that reads the lock as it runs holds the file to it.
- **Rejected**: a scan that refuses a lock compiled in: that was the one place.
- **Measurements**: `measurements/2026-12-27/standalone-s2217-lock/results.md`.
- **Reopens**: a build of code that has this in which cargo names the lock as why a crate is compiled, by its `lock.js`.

## Promotion's second tree reads the cache (2026-12-27, S2216)

- **Weighed**: a further attempt after S1947, not enough because the rule was too loose: it names promotion's builds and a task's, and the second tree, which came
  later (525 T05), is neither. It compiled 117 libraries again that promotion had just put in the cache, 332 of its first build's 560 compile seconds.
- **Weighed**: its own crates left out of the cache, as a task's are, or none. Asked at `staging`'s tip, all that `staging` holds and `develop` does not would count as its own.
- **Rejected**: the second tree filling the cache as the first does: one fill before `develop` moves is enough.
- **Taken**: `unchanged_from_cache`: every crate it builds is asked of the cache. Its test programs are still compiled, 228 of those seconds: the cache keeps none.
- **Measurements**: `measurements/2026-12-27/standalone-s2216-second-tree/results.md`.
- **Reopens**: under 80% (a GUESS) of the libraries it asks for served over a day, by its `units.py`.
