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

<!-- plan-archive: archived 2026-12-25 -->
### D9 The measurement (T06; FR-013, FR-014, FR-015)

- **Place**: `docs/records/measurements/<its date>/525-t06-after-a-failure/`, with `after_failure.py`, `out.txt` and `results.md`. An entry in
  `docs/process/process-decisions.md` names it.
- **Reads**, a line at a time: the lane's log (`snapshot`, `run`, `attribute`, `probe`, `recheck`, `waits`, `lock-wait`, `lock-waited`, `moved` and the taking
  out), the `test` lines of the events' logs for the moment a test failed, and `staging`'s commits for the moment a repair arrived.
- **How the parts add up**: from the failed test to the next `moved` row, each minute goes to one part, the first that holds of a fixed order written in
  `results.md`. What none explains is a part of its own, printed and never spread over the others. The script stops where the parts and
  the whole differ. The gap of 2026-12-25 comes first, minute by minute.
- **What each part should take**, from what it does:

| part | what it has to do |
|---|---|
| to the run's end | the compiling left; after T05 nothing waits for it |
| `develop`'s answer | one crate built and the failed tests |
| the search | a run for each halving of the batch |
| the taking out | a revert, a commit, a repair filed: seconds |
| the wait for a repair | the builder's work, and only for what is built on the change taken out |
| a wait on a lock | nothing of its own: what the holder does under it |
| the next snapshot | one look at `staging`: seconds |
| the next promotion | the changed crates' build and tests |

- **From it**: the builder files each cause of 5% or more (GUESS) as a task of this feature, largest first, with the line of `results.md` it rests on,
  its rule and its three figures. Smaller ones are written down and left. A fix that would change how a bad change is taken out is not
  filed: it goes to the GM first, through the session.

<!-- plan-archive: archived 2026-12-26 -->
### D4 The runner's order (T02; FR-007, FR-008)

- **Order**: a new `lane_tier/src/snapshot/order.rs`. The median is taken from `checks[].minutes` of the last 20 (GUESS) `run` rows that hold the check, by
  its first word. No row: first of its kind. `knobs` still adds `builder-steps`, and its place is no longer the last.
- **What can compile**: `make -n <check>` in the snapshot's tree prints the commands without running them, as `make builder-steps` reads the
  builders' own (`checks/src/checks/builder_steps/ran.rs`, `expanded`). A check is slow where they call `l7r-gate.sh rust`, `mode-a` or `hamlet`,
  or `cargo`, or name a script of ours whose text does. One that `make -n` cannot read is slow too: a wrong guess then costs lateness and
  never a compile before the quick checks. The log of past compiles says nothing of a new check: turned down.
- **`run`**: the questions on ids, reverts and closed features move before the checks; then the quick checks all run; then the slow ones. A
  failure of the questions always ends the run: they are counted against `develop`, which cannot have it.
- **`develop` asked at once**: the one tree goes to `develop`, runs the failed quick check and comes back. The files this touches are the
  batch's own changed ones, whose crates compile anyway, so it costs two checkouts and the check. The same finding: the run goes on. Not the
  same: the run ends, and `red` deals with it as today.
- **Told at once**: a `failed` row in the lane's log as the check ends, and an `asked-develop` row with `develop`'s answer, both before any
  compiling and also when the run goes on. D6 reads the second.
- **The same finding**: a new `lane_base/src/attribute/alike.rs`. The check's own lines, figures and the tree's path taken out: each line of the
  batch must be among `develop`'s.
- **A search**: `red/bisect.rs`, `checked`, takes the same order and early end for a prefix.
- **What runs `builder-steps` with nothing built**: `develop`'s kept tools, by `UNBUILT` in its recipe. So since a209f79190, at a
  median 0.01 minutes (observed 2026-12-25, method: `checks[].minutes` of the lane's log).

<!-- plan-archive: archived 2026-12-27 -->
### D5 Programs that stand built run while the rest compiles (T03; FR-009)

- `side.rs`, `family_by_family`: before the first group's build, every crate that `once.rs` is told has nothing to compile
  (`kept/joined.rs`, `owed`, leaves it out) is asked, and its tests start. Then the groups are built as now. A run of one group goes
  this way too.
- Asking a crate takes the build directory's lock, so these asks hold the first build back by their own time; today they are made after it.
  T03 times them; at more than half a minute in all (GUESS) they go between two builds instead.
- D2's line tells a failure at once, so T03 waits on T01.

<!-- plan-archive: archived 2026-12-28 -->
### D6 A batch that fails only where `develop` does is promoted (T04; FR-010)

- `lane_tier/src/snapshot/red.rs`, `red`: `develop` is asked first of all, before `on_top::take`, `beyond::stands` and the charge. The batch goes on to
  `crate::snapshot::green`, the step a passed one ends by, with its failures on the `moved` row as `reported`, where all of this holds:
  every failed test is failed there by name; every finding of a check is there (D4's row); and no build failed on either side.
- A test that lists findings is one whose failure names files of the repository: `alike.rs` then compares those lines too, figures aside. The
  `panicked at` line stays among them, or a list that names no file would be compared by name alone. Any other test goes by its name.
- `owe_develop` files or joins the one repair before the batch moves. That repair still holds back `main`, by the queue's own rule, so such a failure
  stops at `develop`.
- Anything less: as today, `develop`'s own repair and the rest charged.

<!-- plan-archive: archived 2026-12-28 -->
### D7 `develop`'s answer within ten minutes, in a second tree (T05; FR-012)

Promotion has one tree, and it is the batch's until the run ends. Of 518 runs since 2026-12-22, 120 took over ten minutes (observed 2026-12-25,
method: `minutes` of the lane's `run` rows), and D5 brings failures forward in them. Weighed:

| way | why not, or why |
|---|---|
| Ask at the run's end, as now | misses just the long runs, and D5 adds to them. Turned down |
| Stop the batch's compiling, ask, go on | a group is one `cargo` call: what was half compiled is lost, `develop`'s build replaces the batch's, and every true failure pays. Turned down |
| Keep each crate's program from the last promotion | it would have been `develop`'s own program in only 11 of 43 asks: in the others a crate it builds on had changed since (observed 2026-12-25, method: git over the lane's `probe` rows). Turned down |
| **A second tree with its own build directory** | taken |

- **Its memory**: its compiler processes come from the one count that all builds share (`slot/pool.rs`), so no more run at once than today. One
  crate whose dependencies stand takes 1.42 GiB at the most (`slot.rs`), with about 8 GiB free of 15 (observed 2026-12-25, method: `free`).
  Failed crates alone are asked, one at a time.
- **Its disk**: 450 MB of files, and a build directory that can grow toward the first one's 12 GB, with 39 GB free (observed 2026-12-25, method: `du`,
  `df`). Past 6 GB (GUESS, set anew from T05's first build) the runner empties it when idle and builds it again.
- **Its first build**: as T05 lands, the runner makes the tree and builds in it, once, the tests of every crate `develop` was asked about since
  2026-12-22 (the `probe` rows). It does so in an ordinary compiler place, and waits for nothing meanwhile.
- **The tree**: `builder-tree check-develop <commit>` beside `check` in `builder_tree/check.rs`. `scripts/hooks/lib/tool-source.sh`, `tools_check_tree`,
  must know it, for the kept tools.
- **While the run goes on**: `snapshot.rs`, `make`, starts the check and looks each half second at whether it ended and at what its file gained. A test
  failed twice in an `AGAIN` line: a `failed` row at once, and the ask is started in the second tree by a new `snapshot/beside.rs`; its end is an
  `asked-develop` row. Neither is an `owed` row, so neither wakes anyone. At the run's end `develops` waits for an ask still going.
- **What is asked**: the failed tests by name (`rust-test CRATE=<dir> AGAIN="<names>"`, D1's code as a command), on no kept result. The names that ran tell
  whether `develop` holds the test. A failure with no name asks the whole crate at the run's end, in the second tree too.
- **Why ten minutes should do**: today's ask, build and all, took a median 1.42 minutes and 7.58 at the longest (observed 2026-12-25, method: 44
  `probe` rows, 41 with a time). It would start seconds after the failure and not at the end. The second tree has more to build where it was
  last asked long ago. Every ask counts toward the 19 of 20, the first and one after an emptying too. Should they be missed, the next
  step is to build the second tree after each promotion; not now, since it costs every batch.

<!-- plan-archive: archived 2026-12-28 -->
### D8 Asked again after `develop` passes (T05; FR-011)

- In `red`, when `develop`'s answers are in and before D6's question: each test that failed twice and that `develop` holds and passes is run once more
  by name in the batch's tree, whatever else failed. Every ask of `develop` was made in the second tree or, for a quick check, before the
  compiling, so the program the batch built is still there.
- It runs when the batch's run is over, so the batch's own load is gone. A test that passes is charged to nobody: its failure is taken out of
  what `red` reads, and D3's report says what FR-011 asks.
- Then D6 is asked of what is left. Nothing left, or only what `develop` has too: `green`. Else as today, for what is left.
- `develop` lacks the test: the row says so, no third run is made, and the failure goes on as today.

<!-- plan-archive: T06 to T06 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
