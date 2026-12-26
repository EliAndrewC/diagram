## 2026-11-11: scratch and dead caches swept by age (449 T102, T103)

- **Weighed**: a finished session's scratch and a gone tree's build cache, 38 GB and 54 GB, which nothing removed.
- **Taken**: `scratch_by_age` at 3 days, started by `swept_at_prompt` and stopped by `live_kept`. A crate's variants past its
  newest four went once idle 3 days (both GUESSES), four for a reason not recorded here.
- **Reopens**: a sweep takes a live session's file.

## 2026-11-22: the full disk (451 T158)

- **Weighed**: the disk at 100% with every coverage run failing; 63 GB of `/tmp/t<N>` scratch, 27 GB of it idle over a day; and the
  caches of scratch trees, hours old, which a rule of days could not reach. One warm gate of a
  landing wrote 4.56 GB (451 T158's plan section), from which the floor of 15 GB was taken.
- **Taken**: `scratch_by_age`'s 24 h for scratch a tool names, `landed_scratch`, `dead_directory` on proof, `idle_profiles`' 100 GB
  budget, a session's first prompt sweeping (`swept_at_prompt`), and a crate's newest 16 variants kept in place of 4, since one
  landing's gate touched 13 of one crate's and keeping 4 took live ones. `make cache-clean` took those past the 16 once idle 12 h
  (a GUESS, past any one builder's run), where the day's sweep waited 3 days; past the budget, either took them at any age. All three
  are in 451 T158's plan section, the 13 measured 2026-11-22.
- **Rejected**: a missing worktree's name as proof that a build directory is dead, since a plain scratch clone builds under its own name.
- **Reopens**: a build directory taken that a live tree still built into.

## 2026-11-25: the budget made to hold, and the low-disk start (451 T245)

- **Weighed**: a cache of 190 GB against its 100 GB budget, of which the cleanup could free 27 MB because every tree it held was live;
  and the GM's words in 451 T245 on a share of free space.
- **Taken**: `idle_profiles` and `low_disk`, at the price of a cold rebuild of each profile taken.
- **Rejected**: a larger budget, since the working set grows with each parallel tree; taking only gone trees' caches, 27 MB that day;
  and judging by tree, not profile, since the landing tree's tool build at 13:28 would have kept its 25 GB coverage
  set, last built at 07:34 (measured 2026-11-25, 451 T245's plan).
- **Reopens**: over 5% of the last 50 landed tasks (a GUESS) waited on a cold rebuild of a profile taken, or a gate meets the disk floor
  with the trigger on.

## 2026-11-25: what each tree leaves behind (451 T246)

- **Weighed**: a landed task's copies in the git directory, one of them 335 MB, 1.7 GB of review snapshots and 6.2 GB of the working tree's
  `.gencache`.
- **Taken**: `snapshots_by_age` at a week, sized from the oldest read (the second line of `measurements.jsonl`); `landed_scratch` for the
  git directory; the dead stores and a finished session's scratchpad under `scratch_by_age`; the age shares run by `low_disk` too.
- **Reopens**: a review asks for a snapshot the sweep took.

## 2026-11-27: inside a live build directory (451 T515)

- **Weighed**: a reused tree is never idle, so its cache, 246.8 GB in all, was never reduced and the low-disk start freed nothing.
- **Taken**: `incremental_by_age` at 48 h, then of build units too, pool trees included; the three ages priced are the first line of
  `measurements.jsonl`.
- **Rejected**: the age counted back from now, at the cost of a cold build in a tree left alone.
- **Reopens**: over 5% of the last 50 landed tasks (a GUESS) had a gate or first build slowed by over a minute (a GUESS) by a directory
  taken.

## 2026-11-27: a landed task's scratch in the scratchpad (451 T517)

- **Weighed**: 21.8 GB in a live session's scratchpad, where no age applies while the session runs.
- **Taken**: `landed_scratch` reaches the landing session's scratchpad, by whole task number.
- **Reopens**: a landing takes another task's scratch.

## 2026-11-27: which pool trees stay warm (451 T526, 499 T96)

- **Weighed**: a pool tree no handout could reach held 15 GiB; taken, its next builder's first checks take minutes in place of seconds.
  The GM's words in 451 T301 put time before disk.
- **Taken**: `idle_profiles` passes over the first trees in the registry's order, as many as the pool holds: the builder count and, since
  499 T96, the spare trees a repair takes.
- **Rejected**: keeping the count less the trees held, which chills a tree the next handout takes; and taking the kept trees' coverage
  profiles, 23.2 GB, since coverage repairs build in them.
- **Reopens**: the pool hands out a tree whose cache was taken.

## 2026-11-28: scratch no name explains, and what a build cannot hold (451 T523, 462 T301, 473 T03)

- **Weighed**: 5.3 GB of scratch over 3 days old, 2.1 GB of it under `/tmp/claude-1000`; stray coverage files at the cache's root; and a cache share that waited for
  no build to run, where a build nearly always ran. The GM's words in 462 T301 bar taking an idle cache a later run would reuse.
- **Taken**: `scratch_by_age` covers every other `/tmp` name at 3 days but those a later step reads, and the cache root's loose files;
  those files and `dead_directory` no longer wait for a build elsewhere.
- **Rejected**: an idle age for a whole cache at any free space, on those words.
- **Reopens**: a later step finds a `/tmp` entry it reads gone.

## 2026-11-30: the credential file (464 T60)

- **Weighed**: a tree's GitHub credential file found missing and a sweep suspected, though no rule matched its name.
- **Taken**: `live_kept` passes over it and a directory holding it, whatever a later rule matches.
- **Reopens**: the container makes the file again by itself.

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
