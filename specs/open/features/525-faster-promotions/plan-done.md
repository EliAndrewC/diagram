# 525-faster-promotions - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-25 -->
### D1 The rerun, in the program that failed (T01; FR-001, FR-003, FR-004)

- **Where**: a new `rustc/src/rustc/again.rs`, called by `run_built` as soon as one built program ends with failures, and by `tested` after its
  `cargo test`. The worker that ran the program runs it again; the other workers and the compiling go on.
- **How**: the same program, with the failed names, `--exact` and `--test-threads=1`: nothing is compiled and no other test of it runs. It has
  a temporary directory of its own and the same time limit. `cargo test` is told `--no-fail-fast`, so each program has run before the names are
  asked again. In `run_built`, a crate's later programs, skipped today after a failure, run once the rerun passes.
- **Which names**: those `rustc/src/rustc/failed.rs`, `record`, reads today. No name read, a build that failed, a process or
  file left behind by passing tests: no rerun.
- **Promotion alone**: asked only where `World::make` is `check-tier`, the goal under which the runner starts every check. A search's prefixes and
  `develop`'s runs go through the same goal, so FR-004 needs nothing more. No builder's run, `make done` or validation bears that name.
- **What it should cost**: one start of a program and the failed tests' own times, one after another: seconds, unless a test is slow.

<!-- plan-archive: archived 2026-12-25 -->
### D2 What the runner is told, and what is kept (T01; FR-002, FR-006)

- **One line at once**, written by `again.rs` straight to the check's output, which is the runner's file: `rust-checks: AGAIN` and a record with
  the crate, the tests that passed and that failed again, both outputs' paths and the load.
- **All pass**: the crate's result is a pass, so the runner promotes with no change of its own. `Ran` gets a mark, and `Said::ended` then calls
  neither `keep_green` nor `across::mark`: the crate has no green, and the next run that asks for it runs the test.
- **Some fail again**: the output handed on is the second run's, which names only those. So what reads failures today
  (`lane_base/src/attribute/cases.rs`) charges nobody with a test that passed.

<!-- plan-archive: archived 2026-12-25 -->
### D3 The report (T01; FR-005, FR-006)

- **When**: a new `lane_tier/src/snapshot/again.rs` reads the `AGAIN` lines of the batch's run, of its search and of `develop`'s, after `run` has
  promoted or dealt with the batch.
- **The door**: the runner starts `l7r-gate task-add` in the coordinator's tree, the program behind `make task-add`
  (`lane_dispatch/src/review/at_once.rs`, `task_add`): it takes the next id, commits the one file and puts it on `staging`.
  A tier review's way (`review/carry.rs`) files under a feature alone: turned down.
- **What is filed**: a standalone task for each test. Its header has a field `again:` with the crate and the test's name; a tool that does
  not know a field ignores it. The section holds FR-005's facts and says that only a cause found and mended closes the task.
  `develop` holds a test where `git grep` finds its function in the crate there. The changes are the batch's that touched the
  crate, and where there is one, the task says to start from it.
- **A second case**: the open standalone tasks on `staging` are searched for each test in `again:`. Found, the case is added by the same program
  with `FOLD_INTO=<id>`, which writes a note in the task's file. Today it takes a feature's task alone (`task_add.rs`, `placed`), so T01 lets it
  name a standalone one. The last case under 7 days old: `PRIORITY=first` goes with it.
- **The outputs**: copied, when the line is read, from the last 50 to `l7r-lane/again/<batch>/` in the common git directory. The task names them.
  They go when it is closed.
- **A filing that fails**: one `owed` line, which wakes the session, with the command to file it by.

