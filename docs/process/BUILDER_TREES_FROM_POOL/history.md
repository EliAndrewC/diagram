## Where the code and the text disagreed at the close-out (2026-12-18, 490 T84)

- **Weighed**: the text brought to the code, against the code to the text, for the two disagreements process-drift found in 490
  T81's close-out.
- **Taken**: for the removals, the text brought to the code: the drop was called the one removal, while the layout migration's
  rollback removes pool trees too, by design (463 plan, step 7; commit 3609708488), so the card and why.md name it, as
  do the help of `make builder-tree-drop` and the tree rules in `docs/process/worktrees/part-3.md` (commit 33857db58a).
- **Taken**: for `made_by_pool`'s refusal, the text stands and the code is to follow, filed as 490 T83: the guard refuses a path
  under `.worktrees/` and under the directory trees stood in before it, but its message names only the second, and sends a
  scratch worktree outside that one alone, so a tree moved elsewhere under `.worktrees/` as it says is refused again.
- **Reopens**: the layout migration's rollback retired, or `.worktrees/` no longer a directory the rule covers.

## A pool tree removed by its bare name (2026-12-18, 490 T88)

- **Weighed**: the code brought to the text, against an accepted limit written into why.md, for a spelling `removed_by_pool` covers
  and the guard passes: git takes a worktree by the last part of its path, so `git worktree remove b1`, or a `move`, works from any
  directory, while the guard reads `b1` as a path from where git runs. process-drift could not tell; the guard's code says so.
- **Taken**: the text stands and the code is to follow, filed as 490 T89: a tree removed or moved by its name leaves the next
  builder cold, unrefused.
- **Reopens**: the bare name cannot be matched to a registry tree without refusing correct removals.

## Where free trees past the count filled the disk (2026-12-19, 494 T61)

- **Weighed**: the trees past the count dropped each time a tree comes free, against dropping them at the disk floor alone, which
  would keep a repair's builder a warm tree past the count while the disk has room.
- **Taken**: both moments, `shed_past_count`, as the task filed on the stopped batch asks: 259 GB of the 296 GB disk was cache against a
  budget of 100, and `make cache-clean` could free nothing while a build ran. Two of the free trees were dropped by hand that day, leaving
  43 GB free. The drop by hand takes a tree's bare name (`b9`) too.
- **Reopens**: a `past the builder count` drop on the pool's log followed by a `make` line before the next task lands, on more
  than 5 of the last 50 landed tasks (a GUESS; an upper bound, each drop taken as a task of its own): the trees are then in use
  past the count, and the count or the moment is wrong.

## A plain `mv`, and what a cache holds (2026-12-20, 490 T82)

- **Weighed**: `rm` read by the tree, the cache and the directories above them alone, against an `mv` read too and an `rm` of what
  the cache holds; from 490 T81, which found `mv <cache>/b1 /tmp`, `rm -rf <cache>/b1/*` and `rm -rf <cache>/b1/debug` passing.
- **Rejected**: everything inside a cache refused: a builder heals a stale record by removing its one file, the only removal inside
  a pool tree's cache in the sessions' transcripts to 2026-12-20 (one command, run twice).
- **Taken**: a directory inside the cache, or a glob of every file of one, refused for `rm` and `mv` alike; an `mv`'s destination
  told from what it moves, so a file moved into a directory above the caches passes.
- **Reopens**: a directory of a cache that a session rightly removes by hand, or a cache found emptied by another program.

## A session's own copy and its builders': clones or worktrees (2026-11-26, 451 T285)

- **Weighed**: clones for both, worktrees for both, or a clone for a session and pooled worktrees for its builders. A clone and a
  worktree were made in 3.0 s and 2.2 s, and the build cache of 13 to 14 GB was the same for either.
- **Taken**: builders in worktrees from the pool (`made_by_pool`), since a warm cache is what counts. The GM agreed:
  `specs/503-top-level-tidy/rulings-2026-11-26/part-2.md`. The session's half was given up on 2026-12-02 (463 T140).
- **Rejected**: the sessions moved to worktrees too, at that time: a large change to the tooling to save 300 MB and under a second.
- **Reopens**: a builder's copy that shares no build cache with the pool's.

## A tree freed under its working builder (2026-12-15, 477 T554)

- **Weighed**: a release by hand that asks nothing, against one that looks for the tree's builder; from 2026-12-15, when the
  coordinator meant another tree and freed the one 486 T17's builder was finishing in. Its hand-in was refused for holding no tree,
  holding it again was refused by the memory and builder-count gates, and the pool's file was mended by hand.
- **Taken**: both halves of the task: `working_tree_not_released`, and `freed_work_held_again` for a tree freed all the same.
- **Reopens**: a hand-in refused because its tree was freed under it, once; or `RELEASE_OK` given over a builder that was gone, in more
  than 5 of the last 50 landed tasks (a GUESS, an upper bound, each taken as a task of its own).

## A tree held again without its task's kept commit (2026-12-26, standalone S1009)

- **Weighed**: the kept commit applied to every tree held again, against applied to a clean one and named in one with work in it; from
  2026-12-19T13:37:04Z, when 494 T49's closing half got b5 back clean, without the build half's commit 0c7ac47700, and its hand-in
  was refused for that commit with no command to answer by.
- **Taken**: the second, `freed_work_held_again`: an apply over a builder's own edits could end in a conflict
  they did not ask for, or put in twice what they hold already.
- **Reopens**: a hand-in from a tree held again refused as done and not yet carried, once.

## The memory gate a rehold no longer passes (2026-12-26, standalone S1205)

- **Weighed**: the words of `freed_work_held_again` and of its message as they stood, or without the memory gate. No handout asks about
  memory any more, so both named a gate that a tree held again could not have passed.
- **Taken**: the builder count alone is named, on the card and in the message; what is done is unchanged.
- **Reopens**: a gate on memory put back on the handout.

## Held trees that nobody works in (2026-12-15, 477 T547, 477 T582)

- **Weighed**: the watchdog waking the session for every held tree with no live builder, against freeing those that need nobody. About
  25% of the coordinator's turns on 2026-12-14 and -15 were a read and a restart of the watchdog, mostly for states that mend themselves
  (477 T547). A closed repair's tree stood held over 21 hours, counted against the builders, while an urgent fix could get none (477 T582).
- **Taken**: `ended_builders_tree_freed`, for a run-list builder's end first and then for a closed repair, freed at its close as well.
- **Reopens**: work lost in a tree the watchdog freed, once.

## A close-out's tree handed out under it (2026-12-21, 500 T06)

- **Weighed**: how the pool knows a close-out's tree: a hold in the registry, against one kept beside it. The tree 495 T97's close-out
  ran in read as free, was handed to 500 T04, and the uncommitted record was moved to a keep ref under another task's name.
- **Rejected**: a hold in the registry: the landing of the closed task would end it before the record, and a word added to a hold's tasks
  would move its base ref, its task branch and the holder its hand-in reads (`builder_tree/close_out.rs`, its opening comment).
- **Taken**: `close_out_holds_tree`.
- **Reopens**: a close-out's hold left standing after its close-out ended, in more than 1 of the last 50 close-outs (a GUESS).

## The three trees past the builder count (2026-12-21, 499 T89)

- **Weighed**: the cap at the builder count alone, which `shed_past_count` first read, against the count and three more.
- **Rejected**: the count alone: a repair's tree was dropped at its first release and made cold again, b4 four times on 2026-12-21.
- **Taken**: the count plus the knob `tree-spare`, default 3. The figure is the GM's, by 499 T89's line; no measurement was taken of it.
- **Reopens**: a tree dropped and made cold again for a repair or a fix-up while no more than three trees stood past the count.

## A light tree past the count: shed with the rest, or left standing (2026-12-19, 497 T07)

- **Weighed**: the light trees, for tasks that compile nothing, counted and shed as the Rust ones, against left out of both. 497 T07's plan
  section (item 5) only states the second; it weighs no other.
- **Taken**: left out, in `shed_past_count`: a light tree holds no build cache, so dropping it gives back little disk, and it takes no place
  of the count (the comment in `builder_tree/shed.rs`).
- **Reopens**: light trees found holding a build cache, or enough of them standing free to matter at the disk floor (this entry's own
  trigger, no source's).

## Where four more behaviors belong (2026-12-25, 528 T56)

- **Weighed**: this decision, `COORDINATOR_KEPT_AWAKE`, `POOL_TREES_KEPT_BUSY`, `WHO_MAY_WRITE_WHERE` and `UNCOMMITTED_WORK_NOT_DISCARDED`,
  for the refused release, the tree held again, the ended builder's tree and the close-out's hold.
- **Taken**: this one, as weighed together: each says when a pool tree is held or free, which the handout behind `made_by_pool` reads.
  The summary now says so too.
- **Rejected**: `COORDINATOR_KEPT_AWAKE`: it says what wakes the session, and these trees wake nobody.
- **Rejected**: `POOL_TREES_KEPT_BUSY`: it says which task a free tree takes, not whether the tree is free.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: it says who may write in a tree, not who holds it.
- **Rejected**: `UNCOMMITTED_WORK_NOT_DISCARDED`: it guards work from being thrown away; here the work stands and its builder loses the tree.
- **Reopens**: one of the four changed for a reason that leaves the handout as it was.

## A source's time after a checkout: git's new one, the build's, or none asked (2026-12-25, standalone S167)

- **Weighed**: the times a tree's sources have after a hand-in, a park and a handout, from the finding that a file written back to its
  own content compiles every crate built on it (`docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-25/s138-four-line-change/results.md`).
- **Taken**: `built_times_kept`, the times noted at the hand-in and put back where the content is the same and nothing was built since.
  Replayed over 455 handouts, those with such a file fall from 244 to 3
  (`docs/process/BUILDER_TREES_FROM_POOL/measurements/2026-12-25/s167-times-put-back/results.md`).
- **Rejected**: a note written by every build: each launcher and each check would have to write it, and one that did not would leave an old
  time over a build of other content.
- **Rejected**: cargo's own judgment by content (`-Z checksum-freshness`): it wants a nightly toolchain.
- **Rejected**: no park at the tools' build: the hand-in alone writes the work's files out and back.
- **Reopens**: a tree found running a program its sources do not make, or a handed-out tree's first build compiling a crate whose sources
  its last build had read, on more than 5 (a GUESS) of the last 50 landed tasks.

## A comment's compile: the old time given back, a compiler wrapper, or none (2026-12-25, standalone S1507)

- **Weighed**: how a builder's tree is kept from compiling for a comment, from the GM's ruling of 2026-12-25: "in the builders, I don't want
  comment changes to recompile crates." One comment in `l7r_base` had compiled 23 crates (524 T71).
- **Taken**: `comments_compile_nothing`, the time of the last run given back to a file whose code is the same, in the builders' trees alone.
- **Taken**: a record written by the checks' run, though S167 rejected a note written by every build: a build that wrote none is seen by
  its cargo unit's start, and then no old time is given.
- **Rejected**: a wrapper around the compiler that answers with the last output: cargo would still start it for every crate built on the
  changed one, each in a build slot.
- **Rejected**: the same at promotion and validation: the GM asked it of the builders, and those trees' lines must be true.
- **Reopens**: a builder's tree found running a program its sources do not make, or a red run's line number that misled a builder.

## Promotion's detour over main: the old time given back in one place, or at each checkout (2026-12-26, standalone S1277)

- **Weighed**: where a file that comes back as it was built has its old time back, outside the builders' trees: at each checkout, as
  `built_times_kept` does, or as a run of the checks begins, as `comments_compile_nothing` does.
- **Rejected**: at each checkout: the lane moves its trees in some thirty places, and one passed over would lose the gain unseen.
- **Taken**: `same_bytes_keep_time`, by S1507's record, in every tree not a builder's; by bytes, not by code, since those trees' lines must be
  true. It holds the files compiled in as text too (`built_in.json`, the Makefile), 7 of the 30 files that set such a rebuild off.
- **Taken**: `comments_compile_nothing` removes the launchers' stamps written since the record, which it had left: a test showed one standing.
- **Rejected**: one `test-env` setting in the same change, for the shared crates the guard's and the gate's tests compile in a copy each: it
  changes how every program reads its environment (S1867).
- **Reopens**: a tree found running a program its sources do not make, or promotion's rebuilds of one content above 2% of its build minutes (a
  GUESS) over a day of the event log's `units`.

## A free tree whose builder still lives: waited for, or another made (2026-12-26, S1815)

- **Weighed**: a take refused until the builder ends, against one more tree made under the cap, against the builder ended at its hand-in.
- **Rejected**: refused: 9 takes were in the 24 hours to 2026-12-26T03:10Z, 8 of them in its last two hours, each ending its pass's starts;
  the next take of a freed tree came 37 to 80 s after its release (S1815's plan section).
- **Rejected**: ended at its hand-in: it writes its report after it.
- **Taken**: `made_beside_busy`. The price is a first build of about three minutes in at most `tree-spare` trees, each kept warm after.
- **Reopens**: a tree so made dropped and made again within a day (a GUESS), or builds slower with the spare trees all at work.

## A file put back with its old time: made new, or its text compared (2026-12-26, standalone S1874)

- **Rejected**: its text against the record's: an ordinary edit differs too, and would compile again after a launcher's build.
- **Taken**: `put_back_file_compiled`, by the time: older than the record's close, or a second (a GUESS) before the system's own time of its change.
  Not seen: a file put back at the very time the record knows, after a build no run recorded.
- **Reopens**: a tree found testing a text that is gone, or crates compiled for files a handout only gave their times back.

## The launchers and a file put back with its old time: made new, or only seen (2026-12-26, standalone S1880)

- **Weighed**: `find -cnewer` beside `-newer`, as S1880's title asked, against a new time for the file as well. Seen alone it starts a cargo
  that compiles nothing, cargo reading the same old time.
- **Taken**: `put_back_file_compiled` for the launchers too, the time made new (`scripts/hooks/lib/put-back.sh`). The files the gate gives an old
  time on purpose are named with both their times in `given-times`, so none of them compiles again.
  Not seen: a directory put back by `mv` and added to before the next look, or one above the paths a tool is built from (both seen since S1889, below).
- **Rejected**: the record of the last run asked in place of that list: it knows a file by its time alone, and one put back after a launcher's
  build stands at the very time it knows.
- **Reopens**: a launcher found running the program of a text that is gone, or tools built again for files a handout gave their times back.

## The list read to the nanosecond (2026-12-26, S1749)

- **Weighed**: a further attempt after S167, S1277, S1507, S1874, S1880, S1889 and S1986, not enough because the launchers read times by `stat`, which rounds to
  100 ns here: no listed file fitted, and all compiled again (S1880's second `Reopens` case).
- **Taken**: `put_back_file_compiled` by `find`'s times (`measurements/2026-12-26/standalone-s1749-same-content/results.md`).
- **Reopens**: a rightly listed file made new.

## A directory put back by `mv`, told by its inode (2026-12-26, standalone S1889)

- **Taken**: `put_back_file_compiled` for a directory with an entry added since, and for one above a tool's paths up to the tree: each look keeps
  the inode of every directory it met (`<stamp>.looked`), and a directory that is another one, made before that look, was moved in.
  Not seen: a move before the first look that keeps such a list.
  Since S1975 (2026-12-26) `l7r-gate.sh` with no binary writes that list as a build begins, not at each start: most builders' trees never build one,
  and listing twice a start cost 91 ms of 284 there (25 runs each, by turns).
  Since S1986 (2026-12-26) a directory changed as a look began is listed by the inode that look judged. Left out, one an entry was added to within a
  hundredth of a second before the look was taken for one moved in, and its files compiled again: this entry's second `Reopens` case, met.
  So was one made in the second of the last look, its birth read in whole seconds (uutils' `stat %W`); the fraction is now read from `%w`.
- **Rejected**: every file under a directory whose entries changed made new: each file added would compile its whole crate again.
- **Rejected**: the inode alone: a checkout that makes a directory again gives it a new one, and the files in it tell their own change.
- **Reopens**: a launcher found running the program of a text that is gone, or a crate built again for a directory nobody moved.

## `develop`'s build files copied into a tree: not done (2026-12-26, standalone S1516)

- **Weighed**: a tree handed out with the build files that already stand, found by an index, once S167 and S1507 were live. The GM, 2026-12-25: "after
  that, we can measure and then see whether we need to do the kind of indexing that we're talking about".
- **Rejected**: over 19.5 hours and 247 tasks, crates a task neither changed nor built on took 19% of its compile minutes, 2.6 a task: the most a copy could
  save. Libraries standing ready in any tree were 7%, 0.2 minutes a task at the median; in promotion's, 5%.
- **Taken**: for that 19%, `RUST_BUILD_SETTINGS.unchanged_from_cache` (S1947), since what is missing is the built library, not the copying.
- **Measurements**: `measurements/2026-12-26/standalone-s1516-what-builders-compile/results.md`.
- **Reopens**: crates a task neither changed nor built on past 10% (a GUESS) of its compile minutes though the cache holds them. S1811 read 4% on
  2026-12-27 (its `split.py`, in `RUST_BUILD_SETTINGS`), so this stands.

## An open batch read as the lane reads it (2026-12-26, standalone S1203)

- **Weighed**: a further attempt after 477 T248, not enough because it taught three hand readings of the lane's log one event, a stop
  marked open, and left them hand readings: `again`, `taken`, `revert` and `flaky` after a plain stop still read as a closed batch.
- **Taken**: `removed_by_pool`'s refusal to drop the lane's tree under an open batch, the red-run stop and the status line all ask
  `lane_log::state_of`. Over 684 batches the readings differed for 2 to 4 minutes in each of three, after a `revert`.
- **Rejected**: the missing events added to each list: the next event would be missed the same way.
- **Reopens**: the lane's tree found dropped under an open batch, or a drop refused for a batch nobody works on.
