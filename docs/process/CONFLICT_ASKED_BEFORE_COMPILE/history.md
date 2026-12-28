## A conflict is asked before a builder compiles (2026-12-23, commit 37f1ebb5b2)

- **Weighed**: the conflict left to the hand-in; or asked before a compile, and then which commands refuse and which only tell. The GM asked
  for it that day; no feature's request holds the words, which the commit does.
- **Rejected**: a refusal in `make rust-test` and `make crate-checks`: a builder in the middle of its work would resolve one busy file
  several times. They printed one line.
- **Rejected**: `staging` merged into the tree unasked: the builder would not know its tree had moved.
- **Taken**: `conflict_refused` in `make builder-checks` alone, with its escape; `hand_in_question`, `handed_in_trees_asked` and
  `unaskable_goes_on`. An ask past 10 s was given up and the make went on.
- **Reopens**: a hand-in that passed where this refused, or `STAGING_CONFLICT_OK` taken in more than 5 of the last 50 landed tasks (a GUESS;
  a bound, as `measurements/CLAUDE.md` says).
- **Measurements**: of 74 hand-ins from 19:58Z on 2026-12-23 to 00:23Z, 18 were refused for a conflict, in 13 of 40 tasks; 7 of those
  compiled and tested again (the coordinating session's count).

## Every compile of a builder's refuses it (2026-12-24, commit 0ac24faeef)

- **Weighed**: the one line of `make rust-test` and `make crate-checks`, or their refusal, after the GM said that day that any compile in a
  builder was meant; no feature's request holds the words, which the commit does.
- **Rejected**: the one line: 784 of the day's 785 runs of `make rust-test` cut their output or sent it to a file, so it was not read.
- **Taken**: `conflict_refused` in those two as well, undoing the entry above's first rejection; and `resolution_tested`.
- **Reopens**: what reopens the entry above.
- **Measurements**: of 118 asks replayed against `staging`, 49 conflicted in code when they were asked; of the 69 that did not, 15 did within
  10 minutes and 42 within 30.

## No answer in time refuses (2026-12-24, 524 RN-257, commit be395f3c53)

- **Weighed**: an ask past 10 s going on, as it did; refusing; or a limit of 60 s, which the session had set.
- **Rejected**: 60 s: the GM's words in 524's `request.md`, RN-257, hold that a git command so slow is a fault to escalate, not to allow for.
- **Rejected**: going on without an answer, by the same words.
- **Taken**: `silence_refused`, its limit left at 10 s, once the ask had been made fast enough that a refusal would seldom stop sound work.
- **Reopens**: a ruling of the GM's. Unanswered asks are mended in the ask, never by the limit.
- **Measurements**: at a load of 100 on 22 cores, 2 of 19 asks that met a conflict in a plan had passed the limit. After each thing was read
  once and files merged by keeping both sides were left unread, 40 asks over 9 held trees at a load of 50 to 56 took a median of 1.3 s,
  the longest 3.4 s.

## The decision given its own files (2026-12-25, 528 T70)

- **Weighed**: `BUILDER_STEP_WEIGHED`, whose history held the first two entries above and part of the third; `CHECK_RUN_AT_LATEST_STAGE`;
  `CONFLICT_MARKERS_NEVER_STAGED`; `COMPILER_PLACES_SHARED`; or an ident of its own.
- **Rejected**: `BUILDER_STEP_WEIGHED`: it says who must weigh a step before builders pay for it, not what this one refuses. Its row for
  this step stays there.
- **Rejected**: `CHECK_RUN_AT_LATEST_STAGE`: it moves a check earlier for faults that break `develop`; this one comes earlier to spare the
  builder a second compile, and the hand-in still asks.
- **Rejected**: `CONFLICT_MARKERS_NEVER_STAGED`, which judges files already left in conflict, and `COMPILER_PLACES_SHARED`, which orders the
  compiles that do run.
- **Taken**: an ident of its own, the entries moved here from `BUILDER_STEP_WEIGHED`. No rule's behavior changed.
- **Reopens**: a change to the hand-in that ends its own refusal of a conflict.
- **Measurements**:
  - `2026-12-25T08-03-50Z`: in the 6 hours since silence was refused, 12 conflicts were refused before a compile and 7 asks went
    unanswered, 3 of them with 7 s or more spent starting the program. The escape was not used; its 4 uses all came before. The slowness is filed as S8.

## The ask made to look at less (2026-12-25, S8)

- **Weighed**: which of the ask's steps to mend after 7 went unanswered in 6 hours; the changed files' names given to `git diff`; git's
  writes left unsynced.
- **Rejected**: the names given to `git diff`: it holds each against every file of the index, 2.6 to 3.2 s for 2,000 names.
- **Rejected**: unsynced writes: git syncs no loose object by default.
- **Taken**: develop's kept program asked at once, with no look for a build that fits the tree's sources; on disk only the files
  `staging` changed looked at, not all 41,154; and of the directories a conflict's rules read, only the files the work changed read, not
  each file in turn. The limit stands, and no rule's behavior changed.
- **Reopens**: asks still unanswered in 10 s.
- **Measurements**: the start, in 9 trees at a load of 30, took 0.14 to 2.26 s before and 0.02 to 0.06 s after. The first `git diff` of a
  tree not used lately took 4.3 and 7.5 s, the next under 0.1 s. Directories of some 950 files added whole took 2.3 to 19.3 s while the disk
  was written to, their changed files alone 0.1 to 2.7 s. The whole ask, in four held trees, some of it under added disk writes: 3 of 13 passed the
  limit before, none of 12 after, the longest 9.1 s.

## What the ask writes stands in memory (2026-12-26, S121)

- **Weighed**: why the writing of the work and its merge took seconds, in 2 asks unanswered in the 10 h after S8's landing (2.3 and 5.9 s in the
  one step, 7.3 and 3.7 s in the other): files read anew, the processor, or the disk; then where the ask should write.
- **Rejected**: `/tmp` for the ask's objects: it is the same disk, and the asks waited there as long.
- **Rejected**: a longer limit, by the GM's ruling two entries above.
- **Taken**: the ask's index, its scratch tree and the objects it writes, which nothing reads after it, stand in `/dev/shm` where 16 MiB are
  free there (`ROOM`, a GUESS; an ask holds 11 MB at most), else on the disk as before; and git no longer rewrites the tree's own index, 3.8 MB, as the ask reads it.
  The cause was the making of each file on a disk other work was syncing. No rule's behavior changed.
- **Reopens**: an ask unanswered in 10 s whose time went to the write or the merge.
- **Measurements**: observed 2026-12-26, all beside one writer that synced 256 MB and then 8 small files over and over, at a load of 32 to 52.
  The two steps' git calls alone, for 41 changed files, 32 rounds each way by turns: the longest 9.0 s with the objects in the repository,
  5.8 s in `/tmp`, 0.86 s in memory.
  The whole ask, 80 times each way by turns, the same answer every time: the write 2.20 s at most before and 0.72 s after, the merge 1.86 and
  0.40 s. The whole took 3.6 s at most before and 3.7 s after, its median 0.39 and 0.41 s: what is left is some 0.4 s of processor time, which waits its turn.

## A move of many files asked with what can meet alone (2026-12-26, S1924)

- **Weighed**: why 5 asks went unanswered in the 7 hours after S121's landing, all on moves of hundreds of files; then which of that work bears
  on the answer.
- **Rejected**: a longer limit, by the GM's ruling above.
- **Rejected**: the moved files' names given to `git add`: past 1,000 it refuses, and the whole tree was then looked at twice.
- **Rejected**: a tree's rows always asked by name: `git ls-tree` holds each name against every file, and past some 1,000 names listing the whole is
  quicker.
- **Taken**: where a file both sides changed is gone from the tree, only what came or went is written with the shared files, and no file merely
  edited; those files are read 16 at a time (a GUESS) before git reads them one by one; of a process ident only its decision files are read out; and
  the rules are asked what stops, with nothing they resolve staged and no list regenerated. No rule's behavior changed.
- **Reopens**: an ask unanswered in 10 s on work of any size.
- **Measurements**: observed 2026-12-26, two moves of feature 503 replayed in scratch clones, old and new by turns in the same unoptimized build at
  loads of 29 to 76, the same answers every time. Of 2,345 files standing and 1,860 gone: the median ask 15.3 s before and 4.6 s after, 13 of 21
  past 10 s before and none of 11 after. Of 860 files standing: 8.2 and 4.5 s, 5 of 20 past 10 s before and 1 of 10 after, whose 12.6 s in the write no
  call was seen to cause. S1956 times the optimized program.

## The optimized program timed on a move of many files (2026-12-26, S1956)

- **Weighed**: whether S1924's program, optimized as the checks run it, still needs work on a move of 900 files or more, and what its one slow ask
  waited for.
- **Rejected**: the ask's first reads side by side: 0.2 s of some 5.
- **Taken**: nothing changes. The time is the processor's, used and waited for, and nearly all of it git's; the slow write did not come back in 160 asks and
  its cause is not known. S1924's target of 3 s, a GUESS, is not met. No rule's behavior changed.
- **Reopens**: a builder's ask unanswered in 10 s on work of any size.
- **Measurements**: observed 2026-12-26 at loads of 42 to 83, the same answers every time: the median ask 4.2 to 6.3 s, 1 of 100 past 10 s, at 10.1 s
  (`measurements/2026-12-26/standalone-s1956-kept-program/results.md`).

## A conflict in documents alone refuses nothing (2026-12-26, S2034)

- **Weighed**: a further attempt after 519 T77, S1527, S1572, S1947 and S2033, not enough because the shared cache holds `develop`'s libraries and a tree on `staging`'s newer text
  still compiles them. This refusal sent trees there: 31 of the day's 91 named documents alone, and S152's cost it 25 libraries, 301 s.
- **Taken**: `documents_told`. Since 516 T01 a hand-in asks no compile after such a conflict is resolved, so there was no second compile to spare,
  which is what the check was asked for. The one line, turned down on 2026-12-24 as unread, does here: unread, it costs nothing, since the hand-in stops on the conflict.
  An exception to what the GM asked for on 2026-12-24, that any compile in a builder be meant: every compile still asks, and a conflict in code still refuses.
- **Rejected**: `staging`'s libraries put into the cache as changes land: about 10,450 s of compiling to save builders 2,243 to 2,713 s in the same two hours.
- **Rejected**: a tree put back on its old base when its hand-in is refused: it would spare up to 989 s in those two hours, and each refusal,
  138 that day, would owe the quick checks again.
- **Measurements**: `measurements/2026-12-26/standalone-s2034-staging-text/results.md`.
- **Reopens**: a compile asked again after a conflict in documents, or a builder's documents resolved wrongly because it met them only at the hand-in.

## A change of comments is asked too (2026-12-28, S2502)

- **Weighed**: `make builder-checks` told by the test run whether code changed, which it learns only after this ask; or the ask made wherever `CRATE=` is given.
- **Taken**: the second, `conflict_refused` changed. At most 10 of 2,183 runs in three days were of comments alone, and one that conflicts is stopped by its hand-in all the same.
- **Reopens**: a builder whose change was of comments alone, refused here for a conflict its hand-in then resolved unasked.
