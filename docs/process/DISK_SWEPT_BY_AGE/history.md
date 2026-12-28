## 2026-12-01: four variants in a coverage directory (473 T04)

- **Weighed**: keeping 16, 8, 4 or 3 units of a crate. At 4 the coverage directories gave back 11.5 GB with the same 27 units compiled
  after an edit; at 3 a live build script's run went.
- **Taken**: `variants_last` keeps 4 there and 16 elsewhere, counted by a unit's kind and not its crate's name alone.
- **Reopens**: a coverage build compiles again a unit the rule took.

## 2026-12-01: a scratch name that gives its feature (473 T05, 497 T81)

- **Weighed**: a bare task number is shared by features, so a landing had to leave scratch another feature might own.
- **Taken**: `landed_scratch` takes a name giving feature and task at that feature's landing whatever another started: in the scratchpad
  (473 T05), and in `/tmp` (497 T81).
- **Rejected**: keying an entry to the pool window its last write falls in, since the pool log attributes neither the coordinator's own
  entries nor those older than the log (473 T05).
- **Reopens**: scratch names change form.

## 2026-12-02: a registered tree is never scratch (463 T023, T143)

- **Weighed**: the pool's trees, moved under the main checkout's `.worktrees/`, were named as idle scratch with a command to remove them.
- **Taken**: `scratch_by_age` leaves out the trees of that directory and every tree the pool's registry names, held or free.
- **Reopens**: a pool tree is named or taken as scratch.

## 2026-12-03: a review tree's snapshots (473 T09, T10)

- **Weighed**: 58 snapshots kept whatever their age, 12 of them (about 48 MB) carried by their verdict though no tree owed the unit.
- **Taken**: `snapshots_by_age` keeps one only while it carries its unit's verdict and some tree owes the unit; an event log's hand-made
  copy goes under `scratch_by_age`.
- **Reopens**: a verdict's carry is refused because its snapshot was taken.

## 2026-12-19: the dead builds, and no unit by age (494 T97)

- **Weighed**: 105.8 GB of builds no code could use after crates were split, and an age rule reading a disk that records no reads,
  so that unread and unwritten could not be told apart.
- **Taken**: `dead_builds`, on the GM's go-ahead in 494 T97; `incremental_by_age` judges incremental directories alone, by their writes.
- **Rejected**: a record of the units our builds used, since the tool, guard, lint and coverage builds keep none (494 T97's
  plan section, D7); and a disk that records
  reads, which the GM declined because it slows the builds.
- **Reopens**: a live unit rebuilt because it was taken, or a dead unit standing a day after its tree's `Cargo.lock` changed.
- **Measurements**:
  - `measurements/results/2026-12-22T05-33-33Z/`: the removals since 2026-12-20 by reason: 379.7 GB of dead builds against 6.1 GB of profiles and variants taken
    for space; 14.7% of the disk free.

## 2026-12-19: live variants last, and only for the shortfall (497 T29)

- **Weighed**: the one rule still taking units by age, once unwritten 12 h, which could take a library in use.
- **Taken**: `variants_last` takes nothing within the budget and above 20% free; past either, only what the dead builds, the
  incremental directories and the idle profiles leave short.
- **Rejected**: the 12 h kept for incremental directories, since `incremental_by_age` judges those.
- **Reopens**: the cache stays past its budget with nothing left for this rule to take.

## Where the code and the text disagreed at the close-out (500 T60, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `evict` in `low.rs` (500 T78): the `Some((items, Err(build)))` arm writes no `said(c)` line although `items` were removed. `credentials_kept` in `leftovers.rs` (500 T79): only the file and its direct parent are kept, so an entry holding it deeper is taken whole. `SAME_NUMBER` in `tmp.rs` (500 T80): another feature's start holds a shared number for one day only. `idle_scratch` in `tmp.rs` (500 T80): `rendezvous` is asked only of the names no rule reads. `landed` in `tmp.rs` (500 T80): `shared` counts only starts since `SAME_NUMBER`, so a task another feature started over a day ago and still works is not shared. `outputs` in `tmp.rs` (500 T80): it takes idle `.output` files "under every session of every slug", and its caller `aged` does not filter them by `running` or `c.keep`.
- **Taken**: the text stands and the code is to follow, filed as 500 T78, 500 T79, 500 T80; of 500 T80's four,
  `idle_scratch` alone (the entry of 2026-12-23).
- **Rejected**: the text brought to the code: it would accept what the faults do: when a build runs during a low-disk eviction, the scratch and dead builds it removed are never reported at the next prompt; a wrong write passes - a sweep of an idle entry such as /tmp/t`<N>` deletes a github-credentials two or more levels down, which nothing can make again; a wrong write passes - see tmp.rs::landed, the same defect, which this window causes; a wrong write passes - a listening server's socket under /tmp/t`<N>` or /tmp/tmp.* is deleted after 24 h, as no /proc link names it; a wrong write passes - a landing deletes another feature's /tmp/t`<N>` while that task is open, unless a process holds it; a wrong write passes - a running session's task output is deleted 24 h after its last write, and the session can no longer read it.
- **Reopens**: a fault of 500 T78, 500 T79 or 500 T80 whose mend would leave dead scratch standing that the sweep must take, or would
  slow the sweep or a landing past use.

## 2026-12-04: the main checkout not asked which units it owes (473 T10)

- **Weighed**: the main checkout asked as every other tree is. Asked on 2026-12-04, it listed 110 units, 53 of them the snapshots' own,
  though it is never a workspace.
- **Taken**: `snapshots_by_age` asks every tree but the main checkout. The choice is in commit
  f6d2946ba7's message; 500 T60 wrote it into the text.
- **Rejected**: asking it: nearly every snapshot would have been kept.
- **Reopens**: the main checkout becomes a workspace, or a verdict's carry is refused because the snapshot taken was owed there alone.

## 2026-12-22: the builds an added dependency leaves (501 T89)

- **Weighed**: 95.7 GB of builds the crate splits had left, of which `dead_builds` found 0.5 GB, since a crate that gains a dependency
  leaves nothing gone from the `Cargo.lock`; 27 GiB of disk free, and the GM's words in 501 T89, which put compile time
  before space freed.
- **Taken**: `dead_builds` reads each crate's `Cargo.toml` too, and starts when one moves. A prompt's start passes over the trees that
  have not moved. Swept on a copy, the next build compiled none of the units taken; the real run freed 82.2 GB beside running builds
  (`docs/process/DISK_SWEPT_BY_AGE/measurements/2026-12-22/501-t89-dead-units/results.md`).
- **Rejected**: taking what is merely old, since a build still in use would be compiled again (the GM's words in 501 T89). And a change to
  `low_disk`, whose last two shares any running build holds: with 107 GB of
  317 free after the run, above its 20%, nothing calls for them now.
- **Reopens**: a live unit rebuilt because it was taken; or the disk below 20% free with the dead builds swept and a build always
  running, when `idle_profiles` and `variants_last` would never get their turn.

## 2026-12-23: a shared number, a running session's outputs, and sockets (500 T80)

- **Weighed**: the four faults the close-out of 500 T60 filed against `tmp.rs`. The conversion had written the text the night before;
  the code had chosen three of the four since 451 T158, and its comments say so.
- **Taken**: the text brought to the code for those three: `landed_scratch` leaves a shared number in `/tmp` and the git directory for
  a day after another feature's start, and `scratch_by_age` takes a running session's task output at 24 h, now an exception of
  `live_kept`. The code brought to the text for the fourth: `scratch_by_age` stops at a socket or a pipe under every name, a
  finished session's entries and a clean worktree's among them, where it asked only of names no rule reads.
- **Rejected**: a shared number held in `/tmp` while the other feature's task is open, as in the scratchpad: 451 T158 chose the day,
  and a brief now names scratch by its feature, which no other landing takes.
- **Reopens**: a landing takes scratch another feature still needed, a session looks for a task output the sweep took, or dead sockets
  keep large scratch standing.

## 2026-12-24: a sweep that a busy machine can run

- **Weighed**: the repository's disk fell from 69 to 55 GB free in 40 minutes, with a build always running, and `/tmp` was back at 13.7 GB
  eight hours after its scratch had been moved by hand. 523 T49 asked for the output of gone trees and the builders' `tool/`; 516 T34
  for an end to the scratch in `/tmp`, where on 2026-12-23 `l7r-check` held 7.0 GB and `l7r-pass` 3.9 of the 21.8 there. The fall and the
  13.7 GB were written here by the commit that made the sweep (b1534d8382); no source is
  recorded for either.
- **Taken**: `swept_hourly` and its rules, beside the sweeps at a prompt. `old_versions` changes the earlier choice that no unit goes by
  age while the disk is not short (494 T97, 501 T89): it needs a later build of the same thing as well as the day. Commit b1534d8382
  (2026-12-24) made it; neither 523 T49 nor 516 T34 asks for it, and no ruling that allows it is recorded. The same commit had
  `busy_incremental` take at 6 h what `incremental_by_age` keeps for 48 h, with no ruling recorded either. Looked for again on
  2026-12-25 (S1568): the `request.md` of 523 and of 527 each say they hold no words of the GM's. His nearest are in 501 T89, that the
  cleanup must work for active builders and that performance comes before space; they name no age. The code was left as it is.
- **Taken**: the hourly sweep's exception to `dead_directory`, which had asked for proof since 2026-11-22: a directory naming no tree goes
  once idle 24 h. The case was the output of removed trees that nothing cleared, 24 folders of about 17 GB (523 T49). The 24 h is
  `old_versions`' knob, taken for a reason not recorded.
  The watchdog goes by the last sweep that ended, never by a process, and also says one that freed next to nothing on a filling disk.
- **Rejected**: shortening `STALE_HOURS`, whose rule keeps each crate's newest whatever the age; and deleting scratch where it stands,
  since a mistake could
  not then be undone.
- **Reopens**: builds slowed because a warm tree's units or incremental directories were taken; a directory naming no tree taken
  that something still built into; or the disk below the gate's floor with the hourly sweeps ending on time.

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
