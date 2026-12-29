## The status line's template read once a process (2026-12-28, S2333)

- **Weighed**: a first attempt at this trouble; S2301 mended the crate's git starts and left it aside, naming this task. `segment`'s 109 tests
  start next to no process and took half of `lane`'s processor time. The template library built optimized, or the template kept once read.
- **Taken**: `slow_test_rewritten`, unchanged: the built-in template is read once a process, where each of the 244 lines the tests draw read it
  again, a third of `segment`'s time.
- **Rejected**: the library optimized: 148 processor seconds to build against 30, in every target directory (502 T02).
- **Measurements**: `measurements/2026-12-28/git-starts/lane-tests.md` - each step's share, and the 1.5 s of the crate's other tests: programs
  they start.
- **Reopens**: `segment`'s tests again the larger part of `lane`'s time, with one step of a line's drawing over a fifth of it.

## Two tests of `lane` start fewer programs (2026-12-28, S2347)

- **Weighed**: a first attempt at these two, which S2333 measured and left. Their time is the programs they start: a script and `make`s for
  each case of `quiet_job`'s, and the lane's own command and a real `git`, as programs, in that of `make builders-set`.
- **Taken**: `slow_test_rewritten`, unchanged: three scripts for seven, the same cases in them; and the recipe run over a gate that notes its
  calls, whose words the test then runs by a call on the git in memory. The quiet job's stand-in `make` starts fewer programs too.
- **Rejected**: a stand-in for `make` itself: what the first test asks is whether the real one is reached and the stand-in left behind.
- **Measurements**: `measurements/2026-12-28/lane-child-programs/` - 231 programs and forks before, 105 after; 1.40 processor seconds, 0.57 after.
- **Reopens**: a fault in the recipe of `make builders-set`, or in the stand-in, that these tests let through.

## The lane's five whole runs leave the real git where they run twice (2026-12-28, S2346)

- **Weighed**: a further attempt after S2314, not enough because it left the five it shares with `lane_snapshot` for this task. The cause: one
  set of tests runs in two crates, each for the coverage of its own lines, and the world it stands on could only be the real git.
- **Taken**: `no_process_started`, unchanged. The crate that runs the tests gives their world its ground: `lane_snapshot` the real git,
  `lane_batch` the one in memory with the Makefile's recipes done in Rust. The gate beside a review and the lint head start take a given
  answer first, as the landing does. One gate is still started there, the one that is read while it runs; its recipe asks git nothing.
- **Taken**: `unknown_git_stops_test`: the git in memory learns `diff --quiet -w --ignore-blank-lines` and `merge-tree --name-only`, each held
  to the real one by a script.
- **Rejected**: the five dropped from `lane_batch`: its own lines would lose the tests that drive them. A shell that reads the recipes, as
  `lane_dispatch`'s tests have: more to keep than the few recipes.
- **Measurements**: `measurements/2026-12-28/lane-batch-starts/` - 2,780 starts of git before, 26 after.
- **Reopens**: a recipe changed in `lane_snapshot`'s Makefile and not in `lane_batch`'s `src/tests/held.rs`, which its tests let through.

## Slow tests mended in what lies under them (2026-12-28, S2345)

- **Weighed**: a further attempt after 491 T41 and T46 (of 491 T24's bars), which rewrote these tests, not enough because nothing enforced the
  bar: S1924 added one of 5.7 s two days later (S1638 is to name such a test). And after S2313, not enough because the cause was not yet found: with the starts of the real git gone, 319 tests
  still took 46 processor seconds. A profile of them all named it. The cause: an answer already held is asked again of the disk, or worked out
  again, at every step, commit or file. The tests rewritten one by one, our crates optimized in tests, or that cause taken out.
- **Taken**: `slow_test_rewritten`, unchanged, by the last: the walk up `/proc`, a git directory's real paths and its reading once a line logged, and the git in memory's
  listings, renames, index rows and log patterns. No test was changed, and every crate that stands on them gains.
- **Rejected**: our crates optimized: it slows every build, as `rust/Cargo.toml` says (477 T661, S1594).
- **Measurements**: `measurements/2026-12-28/git-starts/land-hand-in.md`, its second part - 34.3 to 18.7 billion instructions, 3.64 to 1.81 million system calls, 55.4 to 47.9 processor seconds.
- **Reopens**: the crate's tests above 25 s in the mean of promotion, or an answer kept that had changed.

## The hand-in's rolls tried on the tree alone (2026-12-28, S2370)

- **Weighed**: a further attempt after S2345, not enough because it mended what lies under the tests and left them running 332 whole hand-ins.
  The cause: a test of one decision reaches it through the whole hand-in, since the function that decides took the hand-in's own state. All the
  modules rewritten at once, or the dearest first.
- **Taken**: `slow_test_rewritten`, unchanged. `plan::rolled` takes a tree, a feature and its tasks, and six of its eight tests call it so; two whole
  hand-ins still show that its result is committed. The conversion closed out from a successor no longer fills a feature to its cap: the
  filing there is tried in `task_add/src/task_add/tests/cap.rs`. The git in memory works out a text's id once a thread.
- **Rejected**: a file on disk read again only where its times moved, in the git in memory: two writes in one tick of the clock look alike.
- **Measurements**: `measurements/2026-12-28/git-starts/land-hand-in.md`, its third part. S2412 takes the other modules.
- **Reopens**: a roll that works alone and is lost in a hand-in, or the crate's tests above 25 s in the mean of promotion.

## What a described world spends its time on (2026-12-28, S2348)

- **Weighed**: a further attempt after 491 D1, 491 T24, 491 T58 with T37, S2301, S2324, S2345 and S2370. Those of 491 were not enough because nothing
  enforced the rule for a program other than git. S2301 and S2324 were not enough because each counted git alone, so 1,990 `make` a run went by
  unseen. S2345 and S2370 mended an answer worked out again and again, this trouble's other half, and started from no count of programs. The cause: a described world
  started any program it did not know, in silence, where the git in memory stops the test.
- **Taken**: `no_process_started`: a described world stops the test at a program that it neither answers nor names. It names `date`, `sh` and
  `timeout`, and a program given by its whole path. It answers `false`, and a `make` asked where no Makefile stands, in make's own words, which
  a test holds to the real one. A `make` where a Makefile stands is started as before.
- **Taken**: `slow_test_rewritten`: the git in memory makes a file's directory only where there is none. S2345 and S2370 landed three more parts of this while it was
  built, which stand in their form: a log's dates, a tree's top and a text's id, each worked out once.
- **Rejected**: the git in memory at opt-level 2: a third less processor time for these tests, and more than that lost in compiling it
  (`RUST_BUILD_SETTINGS.own_crates_unoptimized` stands).
- **Rejected**: a count of the programs started, as for git: a stop needs no number to keep, and names the program to whoever writes the test.
- **Measurements**: `measurements/2026-12-28/lane-tier-in-memory/results.md`; the time by turns CANNOT TELL, the counts fall. The tests stand some
  13 times above what they need, which goes on in S2421.
- **Reopens**: the git in memory compiled from nothing under once in five whole runs of `lane_tier`'s tests (112 to 171 before S2363), or a
  described world whose `make` a test needed answered otherwise.

## The hand-in's refusals tried on the function that decides (2026-12-28, S2412)

- **Weighed**: a further attempt after S2370, not enough because it took one module and left the rest to this. The cause: a test of one
  refusal reaches it through the whole hand-in, and the git in memory opened every file of a tree at each question. The rest at once, or
  first where the deciding function can be called as it stands.
- **Taken**: `slow_test_rewritten`, unchanged, by the second: ten modules, each keeping a whole hand-in that shows the decision used. The git
  in memory opens a file only where the question compares its text, and names the others from the listing. S2431 takes the modules left.
- **Rejected**: the races for `staging`'s tip rewritten: what they try is the order of the hand-in's own steps. A file kept from one question
  to the next: S2370's reason against it stands.
- **Measurements**: `measurements/2026-12-28/git-starts/land-hand-in.md`, its fourth part - 327 to 280 whole hand-ins, 16.3 to 14.3 billion
  instructions, 1.72 to 1.47 million system calls.
- **Reopens**: a refusal that holds alone and is lost in a hand-in, or the crate's tests above 25 s in the mean of promotion.

## The builder's own run counts a module whole (2026-12-28, S2415)

- **Weighed**: a further attempt after S2301, not enough because its check counted only what a run ran, and a builder's runs the tests that
  the change reaches: a module past the cap was green for every builder and red in promotion, which spent 19.4 minutes over 45 changes on it.
  Ten modules stood past it with no row, as a crate's kept green was never counted. The cause: a count of a part was taken for the whole's.
- **Taken**: `real_git_tests_kept_few`, unchanged. Where a reached test starts git and its module's others could take it past the cap, those run too, for the count alone.
- **Taken**: a run through `cargo test` (`FRESH=1`) counts as well. Promotion asks `develop` by one whether a red crate is red there too; it
  said all five were sound, so the 45 changes were searched for one to blame.
- **Taken**: nine of the ten modules within the cap, most by the git in memory in place of a real repository or of none; S2412 mends the tenth.
- **Rejected**: every module's count kept from its last whole run: one more list to keep true, and wrong as soon as another change lands.
- **Rejected**: a row for each of the ten: the number would stand for good where a line of the fixture mends it.
- **Reopens**: a promotion red by the count over a module that one change alone took past it.

## What stands around a question to the git in memory (2026-12-28, S2421)

- **Weighed**: a further attempt after S2348, which mended the programs started and an answer worked out twice, and was not enough because it took the rest for the
  tests' own work and left it here. The cause: a test of one decision runs whole steps of the tier, each step asks some 80 questions,
  and each question paid for more than its answer. The tests rewritten on values, or what each question costs.
- **Taken**: `slow_test_rewritten`, by the second and a part of the first. A question asked at a repository's own top looks at that one alone, where its files and git directory stand
  there; `reset --hard` writes the files that differ; two commits compared are not looked for among the texts. The tier's tests make their tree by git alone, and one test holds that to the pool's.
- **Taken**: one bad change's places among four and six, tried in ten worlds, are tried in two: every place among up to nine is tried on values by
  `one_bad_change_is_found_in_at_most_ceil_log2_n_runs` of `lane_base`.
- **Rejected**: a linked tree's `.git` file read again only where its times moved: two writes in one tick of the clock look alike, as S2370 found.
- **Measurements**: `measurements/2026-12-28/lane-tier-questions/results.md` - 2,142 to 1,614 million instructions; the time by turns CANNOT TELL.
  The tests stand 12.5 times above what they need. The cause under it, whole steps run for one decision, is left standing for S2457.
- **Reopens**: the git in memory answering for a repository that had left its place, or a fault of the tier's tree that only the pool's own making shows.

## Promotion files a module past its number and is not red for it (2026-12-28, S2428)

- **Weighed**: a further attempt after S2301 and S2415, not enough because both leave promotion red by a count that no change alone answers for.
  check-4460 was red over 45 changes with every test green. S2415 has a builder's own run count a module whole, which stops one change that takes
  a module past its number; two that add a test each still pass alone and meet in promotion. The cause: a rule for whoever writes a test was
  enforced where nobody is writing one. Promotion silent, or red, or saying it and filing it.
- **Taken**: `real_git_tests_kept_few`, changed: red only in a builder's own run of a crate that its change touches. Promotion says the crate, and
  its runner files one task a crate, by the way the watchdog's findings go, which keeps one whose filing failed.
- **Taken**: `make test-times CRATE="<dir> ..." GIT=1` prints the list's rows by the count promotion makes, whole crates.
- **Rejected**: the number raised, or a row added for each new module: the list would grow, and the next two changes meet the same red.
- **Reopens**: a crate's task open for a week while the crate's count climbs, which would say that filing alone does not hold the rule.

## The list of modules past the cap made by a count of whole crates (2026-12-28, S2463)

- **Weighed**: a further attempt after S2301 and S2415, not enough because the first list was made otherwise than by the count, and
  left ten modules out, while a row stayed when its module was mended (S2412). The cause: the list was not made by the count that judges by
  it. That count run once over every crate, or the list left to promotion's filings, which tell of a module past its row and never of a row too high.
- **Taken**: `real_git_tests_kept_few`, unchanged. `make test-times GIT=1` (S2428) over the 98 crates: no module is missing, and two rows went, of
  modules with 5: `hand_in::staging::tests::e2e` of `land_hand_in` and `run::snapshot::tests` of `lane_snapshot`, each held to 5 from now on.
- **Rejected**: the row of `lane_flow` cut to its fullest module's 21: it stands for every module of a crate whose tests are whole batches.
- **Rejected**: a row too high told by each whole run: two in the 16 rows of a day's many mends do not pay for one more line in promotion.
- **Reopens**: two or more rows found above their count at a look.

## What any slow test is asked (2026-12-28, F532.T16)

- **Weighed**: which decision owns two rules that stood in `TEST_COST_EARNED`, a decision about maps, and hold for any test: this one,
  `TARGET_TIME_RATCHETED`, `COVERAGE_FLOOR_FULL`, or an ident of its own.
- **Rejected**: `TARGET_TIME_RATCHETED`: it holds a make target to its time, whatever makes it slow.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it says which lines are owed a test, not what the test may cost.
- **Rejected**: an ident of its own: a cheaper form is how a slow test is rewritten, so changing either would weigh the other again.
- **Taken**: `cheaper_form_sought` and `property_still_proved`, weighed together with `slow_test_rewritten`; the summary widened to cover them.
- **Reopens**: a test made smaller that no longer catches what it was written for.
