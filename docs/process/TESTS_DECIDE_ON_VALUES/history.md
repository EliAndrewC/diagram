## The suites that run the real thing (2026-08-26, 133 T22; placed 2026-12-26, 503 T66)

- **Weighed**: a mock of `make`, git and the shell, against the real ones run seldom; and a decision of its own, against joined to this one.
- **Taken**: `shell_suite_real`, joined: how far tests may run real programs is weighed as one question.
- **Reopens**: a guard's suite whose time holds up the gate though little of what it tests changed.

## The code reads in one place and decides on values (2026-12-16, 491 D1)

- **Weighed**: a plain description of the repository that the deciding code reads, or an interface over git that a test replaces.
- **Taken**: the description, in `no_process_started`; the guards already read a hand-in's state from one.
  Answers RN-194 with `no_process_started`.
- **Rejected**: the interface: the spec's design was a struct, not a trait over git.
- **Reopens**: a module whose decisions cannot be told apart from its reads.

## Five real-git tests a module, in a module of their own (2026-12-16, 491 D4)

- **Weighed**: how many tests of a module stay on real git, and where they stand.
- **Taken**: `real_git_tests_kept_few`, 5 a module, a GUESS. Answers RN-194 with `real_git_tests_kept_few`.
- **Rejected**: the lane's flow tests counted toward a module's cap, since they are no module's.
- **Reopens**: over 5 of the 115 modules past the cap (a GUESS; 2 on 2026-12-25).

## The bars of 100 ms and 10 ms (2026-12-21, 491 T24)

- **Weighed**: the slowest tests alone, or every test over a bar; and slow tests moved to a later stage (477 T647).
- **Taken**: `slow_test_rewritten`, on the GM's words (491 T24; `specs/491-fast-tests/request.md`, RN-223).
  Answers RN-201 with `slow_test_rewritten`.
- **Rejected**: the slowest alone, which the GM ruled out.
- **Rejected**: the later stage, for now: a slow test's red would be met later, a trade held for the GM's ruling.
- **Reopens**: the GM's ruling on 477 T647, or the process reviewer's on a check of a test's time as it is written (RN-195, RN-201).

## Git held in memory for every crate (2026-12-22, 491 T58, 491 T37)

- **Weighed**: a parameter for each guard, or answers given at the one place the guards read git from (491 T58); and the guards' own
  git in memory, or one that every crate's tests reach (491 T37).
- **Taken**: answers at that one place, from a crate that only tests build: `no_process_started` and `unknown_git_stops_test`.
- **Rejected**: the guards' own: a gate crate's tests build `l7r_base` without its test parts, so they could not reach it.
- **Reopens**: a test found green on an answer the real git does not give.

## An ident of its own (2026-12-25, 528 T46)

- **Weighed**: `HOOK_SUITES_RUN_BY_CHANGE`, `COMPILER_RUNS_SUPERVISED`, `COVERAGE_FLOOR_FULL`, `CHECK_RUN_AT_LATEST_STAGE`, or an ident for how
  a test is written to be fast.
- **Rejected**: `HOOK_SUITES_RUN_BY_CHANGE`: it picks which shell suites run again, whatever each one costs.
- **Rejected**: `COMPILER_RUNS_SUPERVISED`: it bounds and records a run of a crate's tests, and asks nothing of how a test is written.
- **Rejected**: `COVERAGE_FLOOR_FULL`: it asks which lines the tests run, not what the tests start.
- **Rejected**: `CHECK_RUN_AT_LATEST_STAGE`: it says at which stage a check runs; the bars hold at every stage.
- **Taken**: this ident, for all four findings, two of which had proposed other names; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-50-00Z/` - 214 tests in 115 `e2e` modules, of 12,692 tests; 2 modules past the cap.
- **Reopens**: a check that refuses a slow test or a started process, which would be a rule of its own.

## A test held to its memory, not its time alone (2026-12-27, 530 T13)

- **Weighed**: a further attempt after 501 T12, 501 T24, not enough because the rule was too loose: they log and warn of a builder's memory
  as it runs, and say nothing of which tests may take it. The bars on time alone, or a word on memory beside them. On 2026-12-21 a builder's
  hand check of its own fix reached 4.7 GB and was killed (RN-225's note).
- **Taken**: `heavy_test_one_off`. Answers RN-225 with `heavy_test_one_off`. The GM's words are in `F491/request.md`, "2026-12-21: no test takes
  gigabytes; heavy integration tests are one-offs (RN-225)".
- **Rejected**: a bar in megabytes: no test's memory has been measured, so any figure would be a GUESS.
- **Reopens**: a census of the tests' memory, which could set the bar.

## The git in memory quotes a name as git does (2026-12-28, S2283)

- **Weighed**: a further attempt after S1433 and S1131, each not enough because of a plain bug: each mended the one reader it met. The
  cause, git's quoting of a name that is not ASCII, stood for every other reader, and the git in memory hid it by printing names plain.
- **Taken**: `unknown_git_stops_test`, whose answers are held to the real git: the git in memory quotes names unless the command, its
  environment or its repository turns that off. The tools turn it off where they start git (`l7r_os::spawn::unquoted`), the shell
  scripts by `make git-settings`.
- **Rejected**: the setting given to every program started, make among them: the test runs would carry it, and hide a reader that
  starts git another way. Also `-c` before the caller's words, which tests and stand-ins match.
- **Reopens**: a tool that takes a quoted name as a path again.

## A test of a program's memory leaves the program's own out (2026-12-28, S2308)

- **Weighed**: the test asked at validation alone, or a smaller world. It held the rule's one start of a real git and of itself, outside an
  `e2e` module, and took 80 of its crate's 81 s, all but a tenth of it reading back 200 MB to pass a bar that counted the program too.
- **Taken**: `real_git_tests_kept_few`, unchanged: the test stands in an `e2e` module and says why nothing stands in. Its bar is on the rise
  over a small world read first, so its files are a third as long, and every fault it is for still turns it red.
- **Rejected**: validation alone: a slow test is not moved to a later stage (`slow_test_rewritten`).
- **Reopens**: the test red where no report holds more, or its crate slow again by it.

## A check counts the tests that start git (2026-12-28, S2301)

- **Weighed**: a further attempt after 491 D4, 491 D1, 491 T24 and 491 T58, not enough because nothing enforced the rule: ten days after it,
  the pace crate's 39 tests built a repository each and started 1,115 git processes a run, in no `e2e` module. The cause: whoever writes a
  test sees neither what it starts nor the rule. Counting by the source's words, by a stand-in for `git` on the `PATH`, or where the tests start git.
- **Taken**: the last, held by `real_git_tests_kept_few`: `l7r_os`'s test build tells a file of each real start and its test's name, and the
  test run refuses a module past the cap.
- **Rejected**: the source's words: a fixture's name does not say what it starts. The stand-in: a shell more for each start, and no test's
  name when tests run side by side.
- **Rejected**: the cap at once for every module: those past it would turn red for whoever edits their crate next, so each keeps its number.
- **Measurements**: `measurements/2026-12-28/git-starts/` - git starts and processor seconds of each test program, and the two crates
  mended: `pace` from 1,115 starts to none, `lane` from 876 to 84.
- **Reopens**: a module past the cap that the check let through, or a test refused though only the real git can answer it.

## The hand-in's tests leave the live scripts to four of them (2026-12-28, S2313)

- **Weighed**: a further attempt after S2301, not enough because nothing was yet done here: it counted `hand_in::confirmed`'s 9 tests on the
  real git and let them stand at their number. They were there for one script, `builder-green.sh`, whose git no repository in memory answers.
  The cause: whole hand-ins, some 80 to 280 git starts each, were run on the real git to try the lines that script writes.
- **Taken**: `real_git_tests_kept_few`, unchanged: 4 tests hold the live scripts to what they write, and ask the reader alone, with no hand-in.
  The whole hand-ins run in memory over the same lines, written by the test. The module's row in `git_starts_standing.txt` is gone.
- **Rejected**: the script answered by a copy of it in the tests: every line of it would be written twice, and only the lines are read.
- **Measurements**: `measurements/2026-12-28/git-starts/land-hand-in.md` - 3,821 git starts to 1,343, 87.1 processor seconds to 70.7.
- **Reopens**: a hand-in refused or let through for a line the live script writes otherwise than the tests' own.

## The batch run's tests on the git in memory (2026-12-28, S2314)

- **Weighed**: a further attempt after S2301, not enough because it was left for later: its check gave each module past the cap its own
  number, `lane_batch`'s four among them. The cause: the run started its `make` where no answer could be given in its place, so a test of
  a whole run needed a real repository for a real `make` to read.
- **Taken**: `real_git_tests_kept_few` and `no_process_started`, unchanged. The landing, the carry and the compile check ask for a given
  answer first, as the lane's other runs of `make` do, so a test says in Rust what they would do. `lane_batch`'s four modules leave the list.
- **Taken**: `unknown_git_stops_test`: the git in memory had passed over `merge-file --ours` outside a repository and cut the ids of a raw
  `diff-tree`. Both now answer as the real git does, and an option of `merge-file` it does not know stops the test there too.
- **Rejected**: `lane_snapshot`'s five end-to-end tests moved here as well: they need the rest of its Makefile in Rust, and go on in S2346.
- **Measurements**: `measurements/2026-12-28/lane-batch-starts/` - 4,363 starts of git before, 2,779 after, 2,753 of them those five.
- **Reopens**: a fault in the batch's run that its tests on the git in memory let through.

## The tier's tests leave the real git, and the git in memory learns a stop (2026-12-28, S2324)

- **Weighed**: a further attempt after S2301, 491 D4, 491 T24 and 491 T58, not enough because each left the tests of `lane_tier`, which starts
  git the most, on the real one: S2301 mended two other crates, and the git in memory lacked what these asked. The cause: a world for the real
  git stood beside the one in memory, and a test took it wherever the one in memory fell short, in place of teaching it.
- **Taken**: every test of its five modules past the cap on the git in memory, as `real_git_tests_kept_few` asks; five stay on the real one, in
  its `e2e`. The git in memory finds several words as a whole word, and a thread that the tier starts is given the test's repository.
- **Taken**: a file that one side moved and the other took away stops a merge, as git does. The git in memory had joined it with no
  stop, the case 491 T58 names to be reopened by; a script runs it on both, under `unknown_git_stops_test`.
- **Rejected**: the build at a higher optimization for the git in memory, untried here: S2348 weighs it with the rest of what these tests take.
- **Measurements**: `measurements/2026-12-28/git-starts/results.md`, "The third mended": 10,032 starts to 897; the time by turns CANNOT TELL.
- **Reopens**: a fault in the tier that its tests let through because the git in memory answered otherwise than git.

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
