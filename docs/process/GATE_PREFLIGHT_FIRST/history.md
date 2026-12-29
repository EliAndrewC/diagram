## A decision only named is not judged whole (2026-12-29, S2897)

- **Weighed**: a further attempt after S2288, S1111 and S2391, not enough because other: each cut what was read of the tree for the decisions a change
  touches, and none asked how much of each such decision the change can move. S1111 timed comments in a few files, which touch few decisions.
- **Taken**: `builder_checks_cheap_first` served and unchanged. A change of ten to forty files names or edits the citers of dozens of decisions
  and the own files of one or two. Only those one or two are judged whole now (`Moves::inside`, `refs/refresh.rs`). Of the others, what a changed file
  can move: the lists, told from the base's and the changed files as the hand-in tells them (`refs/kept.rs`), the rules it names, the tests of the
  changed code, an `untested_by_design` entry naming one of them or a directory above one, and a value's comment in a changed file. A list the check writes is told so too, and the tree is not read whole for it.
- **Measurements**: measured 2026-12-29. 631 runs from 01Z to 17Z took 6.62 processor seconds at the median. Eight landed changes replayed (before the directory entries were judged) as
  their builders had them, optimized builds by turns, three runs each, load 33 falling to 17: at a first run 2.9 to 8.8 processor seconds before, 4.6 in the
  middle, and 0.9 to 2.8 after, 1.3 in the middle; with the lists written already 2.8 and 1.1. Words, exit and written lists were the same in every run.
  By callgrind, on one of 20 files: 38 decisions judged, 6.3 of 9.1 G instructions in them, a third of it task ids looked for in their own histories.
- **Rejected**: an index of what each file cites: the stored `refs.json` lists hold it already, and S1111 built one that did not pay.
- **Rejected**: a kept green for each decision: it would hang on every file that names it, and what is left to judge costs less than the look.
- **Reopens**: the median `cpu` of a day's runs at 2 or above (a GUESS), or a promotion red on a decision that a green check of its builder left alone.

## The gate's answer to a guard ends with the guard (2026-12-29, S2821)

- **Weighed**: a first attempt at this trouble. The kernel's own signal at the asker's death; the gate looking for its asker by itself; or
  `timeout` before the launcher.
- **Taken**: the first, for each gate query and each program asked with a limit (`ends_with_asker`, `rust/guard/shared/os/src/signal.rs`).
  S2810's replay killed guards at a limit while the gate answered them, and 77 tree checks, 7 GB, ran on for up to ten minutes: the
  guard alone kept their limit. `write_held_while_gated` keeps its words.
- **Rejected**: the gate looking for its asker: each program asked would need it, and git cannot be given it.
- **Rejected**: `timeout`: about 100 ms a call, and the process still runs to the limit.
- **Rejected**: the same for the sync-in a guard runs (`within`): a merge ended halfway leaves the tree between two states.
- **Reopens**: a tree check that runs on with its guard gone, or one ended while its guard still waited.

## What a run reads before and after its work (2026-12-28, S2286)

- **Weighed**: a further attempt after S156, S2202, S1975 and S2225, not enough because other: each cut or logged a step between the checks, and the test
  run's own two ends stood in no step. A list of what each source holds, kept by the file's stamp, against searching the sources by git,
  which reads them all as well.
- **Taken**: the kept list, `builder_checks_cheap_first` served and unchanged. By a tree's own unoptimized build, on a run that compiles nothing,
  its end took 0.4 to 1.4 processor seconds where it took 7.2 to 9.8, its start 1.2 or less where it took 1.9 to 6.2 (observed 2026-12-28,
  method: `cpu` of the Phase lines `times-kept` and `shared-began`, five runs before and six after). By the optimized build that builders run
  the saving is not shown: its whole run took 2.0 to 6.0 before. Both ends are steps of the event log now, and `times-back` and `cache-stop`
  with them. The tests are picked once more only where a list written is an input of a crate they test.
- **Measurements**: 61.0 of the 318 minutes of 232 runs were in gaps between steps (2026-12-28, 03:45Z to 05:22Z, the event log), 41.4 of them at the
  test run's two ends. The rise of a run's end from 0.6 to 8.8 s that began the task goes with 12 builders at work where 0 to 2 had been:
  steps whose work is fixed rose about 3 times, so load was not shown to explain all of it, and the reading stood there before it.
- **Rejected**: a file watcher: a listing of a pool tree takes 0.33 s.
- **Rejected**: here, one answer a run to what changed, handed to every step: it changes each of them, so it is S2320.
- **Reopens**: `times-kept` or `shared-began` above 1 s of `cpu` at the median of a day; the kept list goes if that `cpu`
  shows no gain and `checks-other-min` is no lower a week on. That figure alone does not decide it: its 4.4 before left out the gaps between steps, so
  naming them adds their time to it.

## What changed, asked of git once a run (2026-12-28, S2320)

- **Weighed**: a further attempt after S156, S1975, S2077, S2202, S2225, S2288 and S2286, not enough because other: each cut one step, or
  one check within itself, and every step still asked git what the tree holds. One reading handed to every step, against a kept answer that a file watcher keeps true.
- **Taken**: the first, `builder_checks_cheap_first` served and unchanged. The tree is written as one git tree before the first step, as the
  green that is kept needed already, and each step compares git's objects to it: no look at the disk. It is read again only where the
  format or process-idents wrote a file. The test run has it for its pick alone: the tests it starts read the disk. The record of file
  times is left as it is where nothing compiled. Given up: a file written after the reading is not in that run's lists; the end of
  the run compares the tree and refuses the green, as before.
- **Measurements**: comments, spec-lint, md-size and comment-form together, 8 runs of each side by turns, by a tree's own unoptimized build
  (2026-12-28): a median of 2.0 processor seconds without the reading and 0.8 with it, `make how-sure` BETTER; the four answers alike. The
  optimized build, the format and the pick were not timed.
- **Rejected**: a file watcher: S2286's reason stands.
- **Rejected**: the reading handed to the tests too: a test must see the files it writes.
- **Reopens**: a problem of a builder's own files first named at promotion that its checks had not been told of, or one of the four steps at 0.4
  processor seconds or above at the median of a week.

## An index of what each file cites, built and turned down (2026-12-28, S1111)

- **Weighed**: a further attempt after S2288, not enough because other: it left the stored lists parsed at every run and the files of the
  touched decisions' lists read, and named an index as what would end both. Built and tried: rows of each file's names, citations and
  settings, kept by blob id in the git common directory, 100% of a second run's lookups served.
- **Taken**: `builder_checks_cheap_first` served and unchanged. A stored list is searched by its lines, so 297 of them are no longer parsed at each
  run, and a file is read once for all its citations of a decision, not once for each.
- **Measurements**: processor seconds of a build with these crates optimized, as the one that builders run is, the fastest and the lower quarter of
  runs by turns on one machine at a load of 39 to 49 (2026-12-28). Comments in seven files, 25 runs: before 0.70 and 0.80, by the index 0.74 and
  0.82, by the lines alone 0.61 and 0.77. A change of 21 files, 20 runs: 0.58 and 1.01, 0.60 and 1.01, 0.57 and 0.94. One of 218 files, for which
  every setting is read, 9 runs: 4.2 and 9.7, 3.1 and 8.7, 3.9 and 9.4. `make how-sure` says CANNOT TELL of each, so no gain in time
  is claimed. Git's three asks alone took 0.36 to 0.60, before S2320.
  The answers were the same in every run.
- **Rejected**: the index. No gain was seen on an ordinary change, where it spares some 90 to 560 small files and has itself to be opened, and a kept row
  can be wrong where a reader it leans on changes.
- **Reopens**: a check that reads every setting in more than one builder's run in ten.

## The pick looks once, and takes what another tree has read (2026-12-28, S2366)

- **Weighed**: a further attempt after S156, S2225, S2286 and S2320, not enough because other: S156 moved the pick, S2225 cut what one run does again, S2286 took
  the run's ends, S2320 made each look cheap; none counted the pick's three looks or saw that each tree read what another had read.
- **Taken**: `builder_checks_cheap_first` served and unchanged. The pick looks at the tree once. A file's kept views are taken from one list for all trees where
  the tree's own lacks 20 files or more (a GUESS), as after a new commit; an edit's few are computed, since the list costs more to read and write.
- **Weighed**: S2225 turned down a kept reading, for want of a key and a place, at under two seconds. The key was there (path, content id, the stamp of
  the code), and the reading was most of the pick where a tree had moved.
- **Measurements**: 2.93 of the pick's 3.40 G instructions were views computed, where many files had moved (callgrind, the optimized build, 2026-12-28). By a
  tree's own unoptimized build, one run each at a load of 44 to 58: 95.6 processor seconds with no list, 1.55 with the shared one alone. The build that
  builders run was not timed after it: S2374.
- **Rejected**: the shared list read at any file lacked: each edit would read and write it whole (found by the reader of the pick's row).
- **Reopens**: the pick at 1.5 processor seconds or above at the median of a day's lines (a GUESS), or a promotion red on a test that a wrong line of the
  shared list kept from being picked.

## A test run's two ends ask of what moved alone (2026-12-28, S2373)

- **Weighed**: a further attempt after S2286 and S2320, not enough because other: S2286 kept what each source holds, and S2320 spared the end where
  nothing was built. Both left the questions themselves: git's ids of the whole tree at the end, the listing of the sources up to four times, and the
  libraries' texts at each run's start. One listing kept from the start for the end too, against one at each.
- **Taken**: `builder_checks_cheap_first` served and unchanged. The tree is listed once at the start and once at the end, and git is asked of the files
  whose time moved. Which libraries go back to the cache is asked again only where the task, the libraries compiled past the cache or their notes are new.
- **Measurements**: processor seconds, two runs of each side by turns, each figure the mean of five asks, by a build with these crates optimized, at a
  load of 55 to 79 on 22 cores, over a clone of the tree (2026-12-28). The end 1.24 and 1.42 to 0.24 and 0.26; the libraries at the start 0.94 and 1.30 to
  0.02; the times at the start, a file edited, 0.55 and 0.62 to 0.24 and 0.28. A tree's very first run, which has no record, takes 2.4 to 2.7 at its end for 1.4
  to 1.6: it has each file's id from git by its text.
- **Taken**: moved and not removed: the names of the task's own crates, of the libraries' figure above, are now read by the first build that asks, and not by a run that
  compiles nothing.
- **Rejected**: the start's listing used at the end: a file written during the run would be missing from the record, and compiled again.
- **Taken**: given up: a task that takes back its change of a crate keeps its own copy of that library until a new note of it, or the tree's next task.
- **Reopens**: 1 or more lines a run of `times-kept`, `times-back` and `shared-began` together in a day's event log (2.1 before), or a tree found testing a text that is gone.

## A prefix already red asked the red crates alone (2026-12-28, S2395)

- **Weighed**: a first attempt; 525 T02 made the order, and where the snapshot was red in a compiling check a prefix ran that check whole after a red
  quick one. That, against its red crates' own runs, against nothing at all.
- **Taken**: `promotion_cheap_first` changed: the red crates and suites alone, by the runs that a part of a red is searched with. The check is run whole
  where no such run answers the red, or the prefix lacks a red crate. A prefix whose quick checks pass is still run whole: its green moves `develop`.
- **Measurements**: check-4457's five prefixes took 9.9, 15.5, 11.3, 11.6 and 10.1 minutes in `rust-changed`, 58.4 in all. Its two red crates, run on
  `staging`'s tip beside those same prefixes, took 2.1, 6.1, 2.2, 0.6 and 3.0 with their compiling, 14.1 in all (the tier's `run` and `recheck` rows).
- **Rejected**: nothing asked: the search must know whether the snapshot's red is there, or it charges the wrong change.
- **Rejected**: the same for a prefix that a repair laid on it keeps from `develop`: whether it should reach `develop` is open (S2414).
- **Reopens**: a change put out by such a search that did not bring the red, or a red crates' run at half the whole check's minutes or above.

## The pick asks its patterns only of lines that can hold them (2026-12-28, S2374)

- **Weighed**: a further attempt after S2366, not enough because other: S2366 profiled a tree where many files had moved, so the lists hid what an ordinary
  edit pays, the reading of the changed crates.
- **Taken**: `builder_checks_cheap_first` served and unchanged. Six patterns were run over every line of the changed crates; a line's first word is now looked
  at first (`opens`, `rustc/kept/readers.rs`), and the same tests are picked.
- **Measurements**: 2026-12-28, callgrind on the build of develop's 1362c98ede, a change of the crates `checks`, `pace` and `rustc`: 2.02 of 3.69 G instructions
  in the patterns, 1.83 G of them in finding the `impl` and `trait` blocks. Of 73,362 lines that question is now asked of 107. From 12:34Z, when
  the build with S2366 stood, 35 picks took 2.6 processor seconds and 4.7 s of clock at the median,
  some of them by an older kept build. A filtered run of a crate takes 2.1 to 2.8 s less than a whole one (the event log, 5,392 runs).
- **Rejected**: no pick at all, for now: what it spares is near what it cost before this, and in `lane` it is 11 s or more. S2413 weighs it by crate.
- **Reopens**: the pick at 1.5 processor seconds or above at the median of a day's lines (a GUESS).

## A carried setting judged from the files that bear on it (2026-12-28, S2391)

- **Weighed**: a further attempt after S2202, S2288 and S1111, not enough because other: each left the settings of every file read where the changed files did
  not settle the list of old ones, and none counted how often. S1111's `Reopens` named the case: more than one builder's run in ten.
- **Taken**: `builder_checks_cheap_first` served and unchanged. A changed file's unmatched setting or line is followed to the files that could hold its other
  half, and only a change of the list itself reads all. A path is looked up in the sorted files, a directory by the files under it. A builder's
  `check:` lines hold `cpu`, so that a look no longer sets a full machine's clock against a sum of processor seconds.
- **Measurements**: measured 2026-12-28, 62 of the last 250 commits that touch the tooling met the whole reading, one for a changed line and the rest for new or moved
  settings, and 2 changed the list. It was 3.75 of the 6.7 G instructions of a run over S1990's change. In an unoptimized build at a load of 56 to 73, 18.25
  processor seconds for the whole reading, 0.33 to 2.4 for the following, over 16 of the 126 files that met it. The optimized build was not timed after it.
- **Rejected**: the old lines rewritten to where their settings now stand: the list only shrinks, and each later move would owe it again.
- **Rejected**: a file searched for the bare name: a line is of an `N`, which 2,224 of 2,441 files hold. The name must stand where it is set.
- **Rejected**: the row's `should` raised to what the check takes: it is a sum of what the work needs.
- **Reopens**: the ninth tenth of a day's runs at twice the median run or above, each run's `cpu` over that of its own `check:md-size`, a median `cpu` of 2 or
  above (both a GUESS), or a promotion red on a setting that a green check of its builder passed over.

## A crate whose green stands is not picked for (2026-12-29, S2898)

- **Weighed**: a further attempt after S156, S2225, S2286, S2320, S2366 and S2374, not enough because other: each made the pick cheaper or hid it
  beside other work, and none asked whether it was owed. A filtered green is kept by its words, which only the pick can say, so a run over documents alone scanned the crates to learn that it owed
  nothing. S2286's sparing of the second pick was a plain bug: a file that the tests of a crate below declare they read counted as read by each crate above.
- **Taken**: `builder_checks_cheap_first` served and unchanged. A green is kept by the crate's test key and the commit its change is taken from
  too (`rust-checks/reached-<crate>`), and asked before the scan. Where every crate's stands the run ends there. A file the
  checks beside it wrote calls for a second pick only where a crate's own test key reads it. The key finds a file's crate by the file's folders.
- **Measurements**: measured 2026-12-29 (the event log's lines, a day to 17:00Z): 642 runs of `make builder-checks` picked, for 35.9 min; 300 of them built and tested
  nothing (16.1 min), and 93 picked twice (8.9 min, a median 4.1 to 5.2 s against 1.9 to 2.0). The parts of one pick of `rustc`, optimized, at a load of about
  20: the change 0.03 s, the tree read 0.24, the greens asked 0.19 (0.36 before the look-up by folders), the scan 0.67.
- **Rejected**: the kept green by the crate's test key alone: the same code can be another change, whose tests were not run.
- **Rejected**: fewer readings of the tree (`green-tree`, 17.6 min in a night): the first is what each check compares by, the next follows a file the
  checks wrote, and the last shows that nothing moved while they ran. Each answers another question.
- **Reopens**: a test red at promotion that a builder's run had passed over by such a green, or one run in twenty (a GUESS) still picking twice.
