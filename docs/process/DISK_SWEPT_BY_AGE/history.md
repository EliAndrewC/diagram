## The pool's cap kept warm: a rule of its own (2026-12-25, 528 T65)

- **Weighed**: which trees stay warm left inside `idle_profiles`, where 451 T526 and 499 T96 put it, against a rule of its own; and
  `BUILDER_TREES_FROM_POOL`, whose `shed_past_count` reads the same cap, as its owner.
- **Taken**: `pool_cap_kept_warm`, here: it bounds what `idle_profiles` may take, so the two are weighed together. What is kept
  is unchanged. At the builder count alone a repair's spare tree lost its cache, and its first checks took 165.9 s in place of 5.9 s for
  the guard and 197.8 s in place of 3.1 s for the measuring crate (measured 2026-11-27, 499 T96's line).
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says how many trees there are, and would stand unchanged if this sweep took their caches.
- **Reopens**: the pool's cap and the count kept here differ.

## A sweep's start recorded, and the lock waited for (2026-12-25, 527 T04)

- **Weighed**: the sweep started at 6:47 PM ET on 2026-12-24, which left no line. The runner's replacement at 6:53 PM is ruled out: the
  lane's record gives the same process, 1936694, before and after, and the sweep runs in a session of its own. The lock is the likely
  cause: a session's first prompt came at 6:46:54 PM and starts a sweep that takes the same lock, for 88 s at the median of 171
  (first-prompt marks against the guard log's `swept` lines, 2026-12-25 00:02 to 10:56 UTC; the longest 338 s, the lock held 43% of the
  time). That one sweep's own end is no longer in the guard log, so it is not proven.
- **Taken**: `swept_hourly` waits up to 10 minutes for the lock, records its start and then its end or why it gave up,
  and the watchdog says a start left with neither once its time is up.
- **Rejected**: a lock of the hourly sweep's own, since two sweeps would then judge and remove the same paths at once; and a look at the
  process by its number, since a sweep that hangs would pass it.
- **Reopens**: a sweep that gave up at the lock after the 10 minutes, or one said to have died that then ended.

## The shared tools' own target (2026-12-26, S1826)

- **Weighed**: 24 GB in the target develop's tools are built in, 18 GB of it incremental directories, which no sweep read (measured
  2026-12-26, `du`). Cargo names a build by its dependencies too, so each split of a crate leaves the builds above it standing.
- **Taken**: `tools_replaced`, run by the refresh at its end, under the tools' lock it already holds.
- **Rejected**: the hourly sweep, which would have to take that lock, and a refresh started meanwhile leaves without building; and a flat two
  incremental directories a crate, since a library and a program of one name share it.
- **Reopens**: a refresh that compiles again a build this took, or a lane step kept waiting by a removal.

## The budget held beside running builds (2026-12-25, S1008)

- **Weighed**: `idle_profiles` and `variants_last` waited until no cargo or rustc ran anywhere, and with builders at work one nearly
  always does: the caches held 259 GB against their 100 GB on 2026-12-19 (S1008's title, from 494 T61's line). The entry of 2026-12-22
  had named this as its reopening case.
- **Taken**: `live_kept` judges those two by the build directory, as it did the other shares: one that a live process holds a path
  under, or whose run record names a live process, is passed over, and a build elsewhere holds nothing. Asked again before each
  removal; a unit goes under its profile's cargo lock, and a profile is renamed before it is deleted, so that a build beginning
  in it starts from an empty one. Answers RN-133 with `live_kept`.
- **Rejected**: taking cargo's lock for a whole profile, since the lock's own file goes with the profile and a second build would
  then lock another.
- **Reopens**: a build fails or a live unit is built again because the sweep took what it was using; or the cache stands over its
  budget with idle profiles left in it.

## The bundles and passes written on the repository's disk (2026-12-26, S1208)

- **Weighed**: a further attempt after 449 T101, 449 T102, 449 T103, 451 T158, 451 T517, 451 T523, 462 T301, 473 T03, 516 T34, 523 T49,
  not enough because the rule was too loose: each said when scratch leaves `/tmp`, none that it be written on another disk. With the hourly sweep running, `/tmp/l7r-check` held 0.23 GB and the kept folder 4.7 GB of bundles and 2.3 GB of passes
  from 3 days (measured 2026-12-26, `du`). So the scratch had its end, but still filled the smaller disk first for 6 h, and the move
  broke each path: 1,038 links left in the two folders by the moves by hand led to nothing (counted 2026-12-26, `find -xtype l`).
- **Taken**: `bundles_on_image`. The folder is exchanged for the link in one step (`mv --exchange`), so no tool finds the path missing.
  `GUARD_EDIT_STATES_REASON.scratch_free` reads the kept folder as scratch, or a copied `Makefile` in a bundle would be a guard file.
- **Rejected**: another path in the code, since about 60 files and every saved reply name this one; and taking a bundle as its task lands.
- **Reopens**: a guard or a tool that resolves the link and takes a bundle for a file of the repository; or the repository's disk
  short while these two folders hold much of it.

## Loose cache files at 12 h in the day's sweep too (2026-12-28, S1178)

- **Weighed**: a further attempt after 451 T523, not enough because of a plain bug: it judged the cache's loose files and shells by
  the idle time each caller passed, which 451 T158 had split on purpose for old variants, 12 h in `make cache-clean` and 3 days in the
  day's sweep. Variants go by no age since 497 T29; the split stayed. The day's sweep of 2026-12-28 left a shell 25 h idle.
- **Taken**: the code brought to `scratch_by_age` as it stands: the cache's share reads its one idle time itself, and no caller passes one.
- **Rejected**: the text brought to the code, 3 days in the day's sweep alone, since no build reads or writes these files.
- **Reopens**: a build that fails for want of a loose file or a shell the sweep took.

## Git's own cleanup made the night's (2026-12-28, S1418)

- **Weighed**: git starts its cleanup behind a commit once `gc.auto` loose objects stand. At its default of 6,700 that was nearly every
  commit of 2026-12-24 (S1418's title). The 30,000 set by hand that day was in no file, and too low: 4,489 objects were made in the hour
  from 11 PM ET on 2026-12-27 (file times), and 2026-12-25 left 43,852 that no branch holds (the cruft pack's times). One cleanup of a copy,
  at a load of 50, took 292 s and 253 s of processor (measured 2026-12-28, one run).
- **Taken**: `git_cleaned_nightly`, by the runner that starts the hourly sweep, at idle priority.
- **Rejected**: `gc.auto` at 0, since with the runners down nothing would ever clean; and the hourly sweep itself, whose 15 minutes the
  cleanup would take a third of.
- **Reopens**: a cleanup by day that no hand started, or a builder's git command that fails while the night's runs.

## The build directories before the kept scratch (2026-12-28, S2305)

- **Weighed**: a further attempt after 523 T49, 516 T34, not enough because of a plain bug: `swept_hourly` read the moved scratch first and
  through to its last file, and only then came to the build directories, which may begin in two thirds of its time alone. On a busy disk the
  reading took all of that: the sweeps of 04:29 and 05:30 UTC on 2026-12-28 reached no build directory and freed 0.7 and 0.0 GB
  (`disk-sweep.jsonl`). Of 7,085 entries, 1 was old enough by its own time (counted that day, `find -ctime +2`).
- **Taken**: the build directories first; an entry's own time asked before what it holds; and the kept scratch begins nothing in the last
  sixth, a GUESS, which is left for `/tmp`.
- **Rejected**: a share of the time for the kept scratch before the build directories, since one entry's reading can outlast any share; and
  a longer sweep, which hides the reading.
- **Reopens**: moved scratch that stands a day past its 3 days, or a sweep whose time runs out with no build directory reached.

## The watchdog silent while the disk only breathes (2026-12-28, S2108)

- **Weighed**: a further attempt after b1534d8382 (2026-12-24), not enough because the rule was too loose: it had the watchdog speak of a
  fall of 10 GB over three sweeps, which builds take and give back within hours. Of its 16 findings from 2026-12-25 to 2026-12-28 (`watchdog.jsonl`) one
  was of a disk under its bound, `/tmp` at 19.0 GB, and the image was never below 67.6 GB (`disk-sweep.jsonl`). Two more came with
  sweeps that had reached no build folder (S2305) and offered what would not have mended it.
- **Taken**: `swept_hourly` speaks of a disk under its floor, whatever the sweep freed; of one whose low point of 24 hours, against that
  of the 24 before, comes to the floor within a day, and says when; and first of a sweep that reached no build folder, once and then
  daily. The new rule on the record of those days, 86 sweeps, worked in awk: silent on the image, and one finding on `/tmp`, the 19.0 GB.
- **Rejected**: a larger fall or a longer count of sweeps, since the low points of a day are what the builds leave alone; the trend after a
  dip under the floor, which was said as it stood and would be said again all day; and a trend on less than two days of record.
- **Reopens**: a gate refused for want of space with nothing said the day before, or a finding of a disk that then had room all day.

## The caches on the external drive (2026-12-28, S2737)

- **Weighed**: what sweeps a build directory that is a link to the external drive (`BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting`). As
  they stood the sweeps passed over a link, so such a cache would only grow.
- **Taken**: `outside_swept_too`: the drive's folder swept as a second cache, in the prompt's sweep, `make cache-clean`, the dead builds and
  the hourly sweep, where it comes first because its few trees would else be left without time.
- **Rejected**: the sweeps following the link, since a process holds a file by its real path and a held build would read as free.
- **Reopens**: the external drive filling, or the hourly sweep reaching fewer of the laptop's trees for it.
