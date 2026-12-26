## A fresh worktree for each builder, or a standing pool (2026-11-26, 451 T285)

- **Weighed**: the coordinating session making each builder's worktree by hand under a written rule to reuse them, against a pool
  that one tool hands out and frees, with a guard refusing the hand forms; from the day the session broke that rule with each
  builder, and the GM's words of 2026-11-26 (451 request.md, "builder worktrees (451 T285)"), which ask that the tooling do it.
- **Taken**: the pool and the guard (commit 7af8a39d52), `made_by_pool` and `removed_by_pool`, for the reasons why.md gives.
- **Rejected**: the three trees of that day renamed to the pool's own names: the rename chills the cache (451 T285's plan; the
  guard's test build 41.7 s against 0.08 s), so they joined under their own.
- **Rejected**: the landing's, the tooling landing's and the review's trees passed by name: a hand command could take the name
  (docs/process/audits/builder-pool.md).
- **Rejected**: a new cold tree where a free one holds uncommitted work: the cold tree is the failure the pool exists to end
  (451 T285's plan).
- **Reopens**: a builder's first closing checks past five minutes (a GUESS) in a tree the pool called warm, on more than 5 (a GUESS)
  of the last 50 landed tasks (the audit entry's falsifier, given a share).

## The programs the guard reads: their bare names, or any spelling (2026-11-26 and -27, 451 T295, 451 T306)

- **Weighed**: `git` read by its bare name alone, as every guard on the shared walk did, against one reader of a program's name
  however it is spelled; from `/usr/bin/git worktree add` passing this guard (451 T285's plan, its found-and-left item).
- **Taken**: the one reader (451 T295, commit fad80877be), and a program `xargs` runs read too (451 T306, commit 083959304c).
- **Reopens**: a hand-made or removed pool tree by a spelling neither reads.

## The registry's builders' trees, or the whole registry (2026-11-27, 461 T45)

- **Weighed**: `removed_by_pool` protecting the trees a builder may be handed, against every tree the registry names; from the
  lane's tree, which the builders' reading leaves out, so that a hand removal of it or of its 39 GB cache passed.
- **Taken**: the whole registry (commit f2579d2b4f), the builders' reading kept for what counts builders' trees.
- **Reopens**: a tree in the registry that a session rightly removes by hand.

## The lane's tree: no drop at all, or the drop once its lane is at rest (2026-11-27, 461 T49)

- **Weighed**: `make builder-tree-drop` refusing the lane's tree as a held one, whose release is refused too, against taking it;
  the refusal left the escape by hand as the one way to retire the tree and its 39 GB cache, while the guard named the drop.
- **Taken**: the drop takes it once no runner of the lane lives and no batch is open, as why.md's `removed_by_pool` says.
- **Reopens**: a lane's tree dropped under a batch, or one that no drop will take.

## The correctness tier's tree: its own in the registry, or one already there (2026-11-28, 461 T135)

- **Weighed**: the correctness tier running in a tree of its own, held in the registry by a reserved word as the lane's is, against
  the lane's tree or a builder's (461 plan D20). What the drop does with that tree was weighed in no source: 461 T135's commit only
  states it.
- **Rejected**: the lane's tree: the lane and the tier would reset one another's tree.
- **Rejected**: a builder's tree: it takes a builder's place.
- **Taken**: its own tree, in the registry and so under `removed_by_pool`, which the drop takes only while the tier's runner does
  not live (commit bb7fb7c5c7).
- **Reopens**: the correctness tier no longer running beside the lane, so that the two could share a tree; or the tier's tree
  dropped under a live runner (this entry's own trigger, no source's).

## The coordinator's tree: a reserved word in the registry, or a test of its name or path (2026-12-01, 463 T002)

- **Weighed**: how the tooling knows the coordinator's tree: held in the registry by a reserved word, as the lane's and the
  correctness tier's are, against a test of its name or path (463 T002's commit). What the drop does with that tree was weighed in
  no source: the drop takes a held tree only where it is the lane's or the tier's, and 463 T40, which had a handout naming the word
  refused as the other two are, does not mention the drop.
- **Rejected**: a name or path test: the commit calls the registry's word the easier route and gives no other reason.
- **Taken**: the reserved word `coordinator` (463 plan D3; commit 6dcafc0400), its tree never free nor handed out, and so under
  `removed_by_pool`.
- **Reopens**: the coordinator's tree to be retired or moved by the pool's commands (this entry's own trigger, no source's).

## The develop branch layout's directory beside the old one (2026-12-01, 463 T013)

- **Weighed**: `made_by_pool` reading the old `.clones/` alone, against the main checkout's `.worktrees/` as well.
- **Taken**: both, `.worktrees/` only where the layout resolver reads the new layout, so the answers before the cutover stayed
  as they were (commit a45a6bf34a).
- **Reopens**: the old directory gone for good, when its half goes too (476 T100).

## The guard's refusal of a lane runner's kill: a rule here, or its own decision's (2026-12-18, 490 T81)

- **Weighed**: the kill half of the guard's one table row, which 481 T09 moved whole into this ident and
  `LANE_STOPPED_BY_COMMAND` alike, kept here as a rule, against this ident holding the two rules on trees alone.
- **Rejected**: a rule here: it would record `LANE_STOPPED_BY_COMMAND`'s decision a second time.
- **Taken**: the two rules on trees, the card naming the owner of the third.
- **Reopens**: `LANE_STOPPED_BY_COMMAND` retired while the guard still refuses the kill.
- **Measurements**:
  - `results/2026-12-19T01-00-39Z/` - the guard's firings since it was made: one refusal of `made_by_pool` and one escape, seconds apart on
    2026-12-05, none of `removed_by_pool`, and none over the last 50 landed tasks; the pool's log holds no drop.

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
  own content compiles every crate built on it (`docs/records/measurements/2026-12-25/s138-four-line-change/results.md`).
- **Taken**: `built_times_kept`, the times noted at the hand-in and put back where the content is the same and nothing was built since.
  Replayed over 455 handouts, those with such a file fall from 244 to 3
  (`docs/records/measurements/2026-12-25/s167-times-put-back/results.md`).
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
