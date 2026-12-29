# The places that assume there is only one project: how many, and what mending them takes

For the amendment that files the rest of stage 3 (plan D13; FR-021, SC-010; F532.T12). Measured 2026-12-28 with `make split-count` and `TIES=one-project`, on
base 65973a6a3b with T12's change; a figure got another way says so. `make split-count TIES=one-project` prints each place with its file and line.

**In short: about 12 to 20 tasks (GUESS) beyond the 15 to 25 for working names and words**, if the two are done in one pass, package by package. 299 files hold such
a place in working code, and 88 of them are gone through for the ties anyway, so 211 are new. The rough search of that morning, 53 files with the path and 86 naming
the two branches' refs, saw less: it left out `origin/main`, a branch's bare name and every task id.

## What was counted

A place is one name on one line of the factory's code. Comments, documents and records are left out: they run nothing.

| what is written there | in working code | in tests | what it assumes |
|---|---|---|---|
| a path of this repository, `/diagram/...` | 53 | 1,494 | where the project stands |
| its git directory, `/diagram/.git/...` | 4 | 67 | whose reports and queue are read |
| a branch: `refs/heads/staging`, `origin/main`, `"develop"` | 465 | 2,193 | that each project names its branches so |
| a pattern that reads a task's id, `[ST]\d+` | 185 | 52 | that an id needs no project |
| a task's id written out, `477 T112` | 1,923 | 32,555 | that the reader knows whose task it is |

The first four are 707 places in 299 files of 67 packages. Of the ids in working code, 601 are in five lists of the checks and one ratchet, which are the factory's own
records and can stay. The other 1,322 are in 381 files, mostly the reason that a message gives for a rule.

**How far to trust it.** 40 of the first 695 were drawn at random and read; 12 came later with two forms the count had missed. All but one say what they are listed for; the one is `"develop"` as the name of a red's cause, in
`rust/gate/crates/lane_base/src/tier.rs`. A place is told by its form, so most of the 465 branches are not wrong today: a branch looked up in the tree a
command works in is that project's own. They have to go because the names belong in the project's settings (FR-016).

## What it takes, by package

The files marked new hold no working tie, so the pass for names and words does not reach them. They are reckoned at 15 to 26 a task, as in
`stage-3-estimate.md`; a file with both kinds is counted there.

| packages | paths | branches | id patterns | files | new files | tasks |
|---|---|---|---|---|---|---|
| the lane and its landing | 3 | 241 | 24 | 117 | 95 | 4 to 6 |
| plans, reviews, checks and records | 2 | 26 | 93 | 69 | 44 | 2 to 3 |
| tasks and builder trees | 13 | 103 | 7 | 39 | 30 | 1 to 2 |
| guards | 27 | 29 | 14 | 33 | 18 | 1 |
| measurements | 7 | 11 | 28 | 22 | 16 | 1 |
| scripts, workflows, settings | 5 | 55 | 19 | 19 | 8 | 0 to 1 |
| **these places** | **57** | **465** | **185** | **299** | **211** | **9 to 14** |
| first: one place that gives a project's folder and branches, and reads and writes an id with its project | | | | | | 1 (GUESS) |
| the ids in messages, given their project by a program: 232 files that nothing else touches | | | | | | 1 to 2 (GUESS) |
| what this count leaves out, below | | | | | | 1 to 3 (GUESS) |
| **all** | | | | | | **12 to 20** |

The tests need no task of their own. A made-up tree under `/diagram`, or a branch in a test, is that test's project, and an id without a project means the tree's (plan D9). Tests change with the code
they try.

## What the count leaves out

- **Folders outside the repository.** The program does not count them, and SC-010's "0 places" has to include them. 81 files name `~/.cache/l7r-...` or `/tmp/l7r-...` (`git grep`, 2026-12-28, tests and documents left out). Under the build
  cache a tree is told by its name alone, so `b1` of one project and `b1` of another would share a folder. T31 keeps the compile slots and token budget
  common; these folders are in no task.
- **An id handed on.** A function that takes a feature and a task and looks them up says nothing of a project, and nothing in its text shows it. SC-010's test with two
  made-up projects finds those.
- **A bare `"main"`.** It counts only after `"origin"`, since most of the 119 lines that hold it name something else. A few do mean the branch, such as `MAIN` in
  `rust/gate/crates/lane/src/segment/active.rs`, and are read when their package's turn comes.
- **The project's address on GitHub**, in the container's setup, the two sync scripts and the guard of approvals: a handful, each a setting.

## To settle before the tasks are cut

1. **How an id is written with its project.** No form stands yet, so every id counts as bare. The first task above fixes one, and the count must then learn it.
2. **What "0 places" in SC-010 covers.** Read to the letter it takes in the lists of the checks and all the tests. This estimate takes it as working code, those lists left out.
3. **New ones are not refused.** `make builder-checks` refuses a new tie to the maps, not a new place of this sort, so the count can grow until T30.

## Each package

Files and places in working code; `with a tie` are the files that the pass for names and words reaches anyway; the ids stand apart, the lists of the checks left out.

| package | files | paths | branches | id patterns | with a tie | ids |
|---|---|---|---|---|---|---|
| gate/plan | 21 | 0 | 1 | 42 | 5 | 47 |
| gate/task_tree | 13 | 0 | 43 | 0 | 2 | 42 |
| gate/lane_batch | 11 | 0 | 21 | 0 | 2 | 38 |
| guard/shared/queue | 11 | 0 | 12 | 12 | 0 | 10 |
| gate/checks | 10 | 1 | 8 | 5 | 7 | 22 |
| gate/lane_snapshot | 10 | 0 | 38 | 0 | 1 | 28 |
| gate/land_run | 9 | 0 | 23 | 1 | 6 | 97 |
| gate/lane_dispatch | 8 | 2 | 18 | 0 | 3 | 44 |
| gate/lane_tier | 8 | 0 | 15 | 1 | 2 | 6 |
| gate/lane_watch | 8 | 0 | 18 | 2 | 1 | 5 |
| gate/task_brief | 8 | 0 | 34 | 1 | 1 | 126 |
| guard/questions | 8 | 0 | 6 | 8 | 0 | 9 |
| gate/land_hand_in | 7 | 0 | 6 | 2 | 1 | 23 |
| gate/measure_session | 7 | 1 | 3 | 11 | 1 | 11 |
| guard/shared/records | 7 | 0 | 0 | 13 | 2 | 34 |
| gate/lane_runner | 6 | 0 | 25 | 0 | 1 | 7 |
| gate/pace | 6 | 0 | 9 | 1 | 0 | 0 |
| gate/process_checks | 6 | 0 | 1 | 7 | 1 | 10 |
| gate/task_add | 6 | 0 | 7 | 5 | 1 | 34 |
| guard/shared/check_rounds | 6 | 0 | 2 | 8 | 2 | 8 |
| guard/shared/lane | 6 | 0 | 15 | 1 | 0 | 16 |
| guard/tree_rules | 6 | 3 | 5 | 0 | 2 | 0 |
| gate/lane | 5 | 0 | 8 | 0 | 0 | 3 |
| guard/run_state | 5 | 6 | 0 | 0 | 5 | 2 |
| guard/shared/event_log | 5 | 0 | 1 | 9 | 4 | 0 |
| gate/measure_where | 4 | 0 | 1 | 7 | 3 | 10 |
| gate/review_ledger | 4 | 0 | 1 | 5 | 1 | 19 |
| gate/task_base | 4 | 0 | 9 | 0 | 0 | 4 |
| gate/wait_reply | 4 | 13 | 5 | 0 | 3 | 260 |
| guard/session | 4 | 0 | 2 | 5 | 1 | 1 |
| guard/shared/text | 4 | 1 | 4 | 2 | 1 | 0 |
| guard/src | 4 | 11 | 3 | 0 | 3 | 8 |
| scripts/gates | 4 | 0 | 4 | 2 | 1 | 20 |
| scripts/hooks | 4 | 1 | 6 | 0 | 3 | 25 |
| scripts/make | 4 | 2 | 3 | 1 | 2 | 100 |
| gate/core | 3 | 0 | 3 | 1 | 2 | 1 |
| gate/measure | 3 | 0 | 1 | 7 | 0 | 7 |
| gate/measure_lane | 3 | 0 | 3 | 2 | 0 | 12 |
| guard/command_rules | 3 | 4 | 6 | 0 | 2 | 3 |
| guard/shared/os | 3 | 1 | 2 | 3 | 1 | 1 |
| guard/upkeep | 3 | 3 | 7 | 1 | 2 | 3 |
| gate/ci | 2 | 0 | 5 | 0 | 1 | 0 |
| gate/cohort | 2 | 0 | 2 | 0 | 1 | 7 |
| gate/land_base | 2 | 0 | 5 | 0 | 0 | 0 |
| gate/land_carry | 2 | 0 | 2 | 0 | 0 | 12 |
| gate/land_filing | 2 | 0 | 4 | 0 | 0 | 37 |
| gate/lane_base | 2 | 0 | 5 | 0 | 0 | 0 |
| gate/measure_time | 2 | 0 | 2 | 1 | 0 | 43 |
| gate/plan_procedure | 2 | 0 | 4 | 0 | 0 | 3 |
| gate/reviews | 2 | 0 | 4 | 0 | 1 | 5 |
| gate/task_tick | 2 | 0 | 1 | 1 | 1 | 11 |
| gate/trials | 2 | 6 | 0 | 0 | 2 | 0 |
| guard/shared/lane_facts | 2 | 0 | 2 | 0 | 0 | 0 |
| .claude/settings.json | 1 | 1 | 0 | 0 | 1 | 0 |
| .claude/workflows | 1 | 0 | 2 | 14 | 1 | 15 |
| gate/author | 1 | 0 | 2 | 0 | 0 | 0 |
| gate/measure_usage | 1 | 0 | 1 | 0 | 0 | 1 |
| gate/review_worlds | 1 | 0 | 2 | 0 | 1 | 0 |
| gate/rustc | 1 | 0 | 1 | 0 | 0 | 42 |
| guard/shared/held_git | 1 | 0 | 2 | 0 | 0 | 0 |
| guard/shared/hooks | 1 | 0 | 0 | 1 | 0 | 0 |
| guard/shared/tree_walk | 1 | 0 | 0 | 1 | 1 | 2 |
| scripts/container | 1 | 1 | 0 | 0 | 1 | 3 |
| scripts/git-hooks | 1 | 0 | 1 | 0 | 0 | 0 |
| scripts/land-tooling.sh | 1 | 0 | 8 | 0 | 1 | 1 |
| scripts/sync-with-main.sh | 1 | 0 | 31 | 0 | 1 | 1 |
| scripts/take-tip.sh | 1 | 0 | 0 | 2 | 0 | 1 |
