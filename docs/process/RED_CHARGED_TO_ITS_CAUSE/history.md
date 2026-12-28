## The state at the change asked too (2026-12-27, S2139)

- **Weighed**: a further attempt after 527 T05, S108, 499 T04, 477 T194 and 497 T44, not enough because the rule was too loose: the first three
  asked only what stood before the change, where a red that a later change brought is green too, and the last two asked no run.
  Asked at the change for crates' tests alone, or for every placed unit; and the later changes searched by the snapshot's whole checks in
  the usual order, or by the red's own runs with the likely ones first.
- **Rejected**: crates' tests alone: a later change that alters a check's rule does the same to whoever edited the file.
- **Rejected**: the whole checks, where a short run answers the red: each prefix would cost minutes, for a red of one crate.
- **Rejected**: the likely changes alone: a test may read what no manifest names, so the others are searched after them.
- **Taken**: `prefix_before_asked`, widened in promotion and validation. In promotion `check-3716` had put out 498 T07 for a red of 509 T19's,
  and `check-4258` put out S1059 for one of S1772's. Validation's gap was read in the code, and not seen to happen.
- **Reopens**: a change ejected or refused by promotion or validation for a red that a later change of the set brought.

## A batch red only where `develop` is (2026-12-27, 525 T04)

- **Weighed**: a further attempt after S2032 and S2093, not enough because other: their hold spares a red snapshot run twice, and
  held with it work that the red says nothing against. As before, held until `develop`'s repair is in; promoted where every failed test fails on `develop` by name; or by name and by
  what it said, figures aside. And whether an open repair of such a red still holds the snapshots after it.
- **Rejected**: held: no change of the batch brought the fault, and none mends it by waiting.
- **Rejected**: by name alone: a test over a list of files fails on both sides, and in `check-4091` and `check-4092` the lists differed.
- **Rejected**: by every word but figures: `check-4060` and `check-4257` failed the same but for a clock time and a scratch path.
- **Rejected**: held after it: the next batch would wait for the same fault. It is held where the batch's own failure cannot be told from
  `develop`'s, since nothing would be put out and each snapshot would be red again.
- **Taken**: `develop_red_promoted`, and `known_red_not_run_again` narrowed by it. `main` still waits for the repair.
- **Reopens**: a batch promoted with a failure that `develop` did not have; or a red of `develop`'s carried by promotions for a day.

## A failure whose cause is gone (2026-12-27, 525 T05)

- **Weighed**: a further attempt after 501 T03, 501 T59, 501 T60, 519 T31, 525 T01, 525 T02 and 525 T04, not enough because the rule was too loose: `develop` was asked, and its
  pass blamed the batch though the cause might have gone since; the rerun comes seconds after the failure, and a longer cause fails it twice.
- **Weighed**: a failed test that `develop` passes charged to the batch, or run once more on it. And `develop` asked after the run, in it
  by stopping the batch's compiling, from the programs of the last promotion, or beside it in a second tree.
- **Rejected**: charged as before: in check-4001 the machine was mended between the batch's run and `develop`'s, and a pass was read as
  the batch's fault (the three cases held batches about 32, 8 and 10 minutes, observed 2026-12-25, method: the lane's log).
- **Rejected**: after the run: three of 42 answers came later than ten minutes after the failure: 12.2, 16.8 and 17.9.
- **Rejected**: the compiling stopped: what is half compiled is lost, and every true failure pays. The kept programs: they would have been
  `develop`'s own in 11 of 43 asks.
- **Taken**: `asked_again_after_develop`, and `develop_asked_first` in a second tree, `check-develop`. Its build directory is emptied past
  6 GB (a GUESS). Of 87 asks in the first tree none took over ten minutes, 33 about a crate not asked about before among them: median
  1.0, longest 7.58 (observed 2026-12-27, method: `minutes` of the lane's `probe` rows).
- **Reopens**: a batch promoted so after which `develop` fails a test it had passed; or `after` above ten minutes, or no answer, in more than one of
  20 `asked-develop` rows: then the second tree is built after each promotion.

## The tip asked beside the search (2026-12-27, 525 T07)

- **Weighed**: a further attempt after 497 T44, 519 T29, S1788, S120 and S2081, not enough because other: they say when `staging`'s tip is asked and which prefixes
  need no run, and the search stood still while it was asked. The whole crate or its failed tests; and before the search, between its prefixes, or beside them.
- **Rejected**: the whole crate: a test that failed twice failed alone, so its name is enough. What it gives up is a second failure of
  that crate which the first hid: the next snapshot runs every changed crate whole, so none reaches `develop` by it.
- **Rejected**: the search kept waiting: a tip still red, 33 of the 50 answers, cost 40.9 minutes that changed nothing.
- **Rejected**: the prefix under way stopped as the tip passes: a green one moves `develop`, and half a build is lost.
- **Rejected**: a repair or an open task asked by name too: a green closes those, so their crates are run whole still.
- **Taken**: `mended_red_ends_search`, its tests asked by name in the second tree beside the search. A change is put out only after the answer.
  50 such questions took 84.9 minutes from 2026-12-24 to 2026-12-27 (observed 2026-12-27, method: `minutes` of the lane's `recheck` rows with no
  repair and no task).
- **Reopens**: a change put out though the tip passed its failed tests; or searches that a pass ends later than they would have ended waiting, more often than a
  red answer spares them the wait.

## The second tree's size follows what it was built to (2026-12-27, S2216)

- **Weighed**: when the build directory of `check-develop` is emptied. At 6 GB (525 T05's guess) its first build had already filled 96% of that; once past it, a build as large
  would end past it again, and be made anew at each start of the runner, 25 to 99 a day.
- **Rejected**: a larger fixed size: the next growth of the code meets it again.
- **Taken**: `develop_asked_first` stands as it is. The directory is emptied past twice (a GUESS) what it held once built, which the lane keeps with the mark that it was built.
- **Reopens**: more than one `develop-built` row with crates in a day.

## A repair closed with nothing tested (2026-12-28, S2318)

- **Weighed**: a further attempt after 489 T77, 501 T72 and S1788, not enough because a plain bug: `check-4441`'s repair r752 was closed in 23 seconds
  on a pass of the crate's folder, given to `make` as if it were a check, and `check-4442` was red in the same test. Which of a part's units are
  checks told by the snapshot's own red checks, or by the unit's form; and whether a pass of `make` with no recipe counts.
- **Rejected**: by the unit's form: a red of a new kind would be read wrong again.
- **Rejected**: that pass counted, with the units alone told apart: the next name that is no check would close a repair too.
- **Taken**: `mended_red_starts_no_builder` stands as it is. A part keeps the checks its snapshot was red in, and in promotion a run in which
  `make` had no recipe for a word is red.
- **Reopens**: a repair closed as passing on `staging`'s tip by a run in which no test and no check ran.

## A failure met before its mend (2026-12-28, S2087)

- **Weighed**: a further attempt after 489 T77, 501 T72, S1788 and 525 T01, not enough because a plain bug: 525 T01's report read every attempt
  of the batch and told each as the whole batch's. The others ask `staging`'s tip, for a repair alone, and a pass there proves nothing of a test
  that fails now and then. `check-4217` failed a test in the prefix 80d15f0206, which lacks S1994's mend 27ccf7b2cf; S2079 was filed for it, named
  the mend among the likeliest causes, and told one failure as two. Which mends count: a change of the batch, or any on `staging`.
- **Rejected**: the batch's changes alone: a mend handed in as the batch ran leaves the same needless task.
- **Rejected**: a withdrawn task counted as closed: it mended nothing. S2079 itself was withdrawn.
- **Rejected**: a closed task of the test ending every later report: a failure in a run that holds the mend shows that the mend was not enough.
- **Taken**: `failed_test_run_again_alone`, each case by the commit its run was at, which the lane's row of the attempt names. A failure
  that a mend answers keeps its row, with why no task was filed.
- **Reopens**: a task filed for a failure whose run lacked the change that closed the test's earlier task; or a failure passed over so whose test then
  failed in a run that held the mend.

## Promotion shut in by its own tool (2026-12-28, S2460)

- **Weighed**: a further attempt after 503 T58 (`BUILDER_STEP_WEIGHED`), S2197, S2032, S2093, S1251 and S2428 (`TESTS_DECIDE_ON_VALUES`), not enough because other: each mended one way to stand still,
  and none asked whether a red could end at all. `develop`'s build of the tools judges a snapshot, and `develop` takes nothing red, so a mend of the
  tool waits behind its own red. check-4460 was red for a list compiled into `l7r-rust`, check-4461 for a row that no reader had seen, with no test failed in
  either; check-4462 for that list again and for 115 failed tests of `task_tick`. `develop` stood from 13:38Z. check-4134 and 4310 were `develop`'s build looking for a file where
  the snapshot had moved it. The GM: "it looks like promotion
  has been stuck for over an hour, huh?" The cause: what judges a snapshot is older than the snapshot, and any fault it names holds everybody.
- **Rejected**: the snapshot's own build of the tools: each run would build them first, and a tool broken on `staging` would judge itself.
- **Rejected**: every red without a failed test let through: a crate that does not build fails none, and `taken-ids` and `reverts-develop` keep
  wrong work off `develop`. The check itself says what holds, never the lane by the check's name or words.
- **Rejected**: `make develop-fix` run by promotion itself: which commit is the mend is a judgment.
- **Taken**: `no_test_red_filed`, `limits_read_from_tree`, `standing_red_told_with_fix`.
- **Reopens**: `develop` without code for over an hour while a change waited; or a task filed by `no_test_red_filed` open 24 hours after.

## A git that gave no answer (2026-12-28, S2612)

- **Weighed**: a further attempt after S2087, not enough because a plain bug: any failure of `git merge-base --is-ancestor` was read as "the run did not hold the mend", so a
  failure was passed over with no task, though S2087 said such a case is filed. `red/stands.rs` read a red snapshot the same way. Read in the
  code, then shown by a test at each site; not seen in the lane's log. Whether every site that asks so is changed, or those where the wrong answer loses something.
- **Rejected**: every site: elsewhere no answer already leads to a refusal, a wait or a run more. In `waits.rs` "came after the revert" is
  the answer that charges no sound dependent with a red, and three tests hold it.
- **Rejected**: git asked again until it answers: a commit that is gone never answers, and the task filed costs less than a fault lost.
- **Taken**: `failed_test_run_again_alone` and `mended_red_starts_no_builder` stand as they are. That a run lacks a commit is taken on git's own word alone.
- **Reopens**: a failure passed over, or a red joined to a repair handed in since, whose run's commit git could not read.
