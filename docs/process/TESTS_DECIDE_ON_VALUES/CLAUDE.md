A test costs no more than its proof needs: a unit test of the Rust tooling hands its code values and starts no process

- `no_process_started`: a unit test starts no `git`, `make` or other program. The code reads the repository, the files and the clock in
  one place and decides on what was read, and the test hands those values in. Where the code asks git as it goes, the test's git is
  held in memory (`rust/guard/shared/held_git/`), and a launcher or another program is answered by a stand-in. A described world
  (`rust/gate/crates/task_tree/src/told.rs`) stops the test at a program that it neither answers nor names, `make` on a real Makefile apart.
- `unknown_git_stops_test`: the git in memory stops the test at an option it does not know, never answers by guess. What it does
  answer is held to the real git by scripts run on both. Instead: teach it the command, with its step in those scripts.
- `real_git_tests_kept_few`: a test that only a real program can answer stands in its module's own `e2e` test module, at most 5 a module
  (a GUESS), with a comment saying why nothing stands in for it. `make rust-test` and `make builder-checks` count the tests of each module
  that start the real git, in an `e2e` or not, and refuse a crate that the change touches where one holds more. Promotion is not red for
  it: it files the crate as one task. The modules past the cap on 2026-12-28 keep their own number, which only goes down
  (`rust/gate/crates/rustc/src/rustc/git_starts_standing.txt`, its rows from `make test-times CRATE="<dir> ..." GIT=1`).
- `slow_test_rewritten`: a unit test of 100 ms or more is rewritten. One of 10 ms or more is too, unless a named list gives its reason. A
  slow test is not moved to a later stage instead, and one taken out is mapped to the test that now checks its decision.
- `cheaper_form_sought`: of any slow test it is asked what takes its time, and whether a cheaper form gives nearly all its value: one case
  and not a sweep, two directions and not four, one axis of a table and not the product.
- `property_still_proved`: the smaller form drops size and repetition, never what the test asserts.
- `heavy_test_one_off`: a test that needs gigabytes of memory is no unit test. An integration test that heavy is a one-off, run by hand on
  purpose, and never part of a builder's checks, promotion or validation. No bar in bytes is set: none is measured.
- `shell_suite_real`: a guard's shell suite, unlike a unit test, runs the real `make`, git and shell in a scratch directory, not a mock of
  them, and only when what it tests changed (`HOOK_SUITES_RUN_BY_CHANGE`).

No check holds the first rule outside a described world, or those from the fourth on; whoever writes or reviews the test does. No escape for any rule.
