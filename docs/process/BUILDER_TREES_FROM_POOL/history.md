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

## A refused take's hold left standing (2026-12-28, standalone S1283)

- **Weighed**: a further attempt after 500 T06, not enough because of a plain bug: the recipe took the hold, then asked the take, and
  dropped nothing where it was refused. `light1` stood held for 502 T61 from 01:55 to 02:07 UTC on 2026-12-24, till freed by hand.
- **Taken**: the recipe frees after a refusal, `close-out-free ... since=<when it asked>`, in `close_out_holds_tree`; and
  `PROCEDURE_BY_TASK_KIND.opening_check_first` looks a close-out task up as the take does, so that refusal comes before a tree is taken.
- **Rejected**: the take asked first, the hold after: the take moves the tree, which a handout could then have in the meantime.
- **Rejected**: a free with no time: a take asked again would drop the hold that a close-out's uncommitted work stands under.
- **Reopens**: a hold found standing after a refused take, or a close-out's brief whose `make procedure-take` is then refused.

## The task a command leaves out (2026-12-29, standalone S2903)

- **Weighed**: the registry asked by the `Makefile`, for a named list of targets, against each target's own tool asking it, against `T=` and `F=`
  exported to a builder's shell at its launch.
- **Taken**: `task_left_out`, by the `Makefile`: one place, before any recipe's own refusal.
- **Rejected**: exported at the launch: a tree handed on or a session's own shell would hold the words of another task.
- **Rejected**: every target that takes `T=`: for some it is another task's, and for some its absence has a meaning.
- **Measurements**: `measurements/2026-12-29/standalone-s2903-left-out/results.md`.
- **Reopens**: a command found to have worked on a task its caller did not mean.
