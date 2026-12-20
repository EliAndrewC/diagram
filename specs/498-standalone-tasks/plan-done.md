# 498-standalone-tasks - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-20 -->
### T01 (what the move must touch, counted before anything is built)

Observed 2026-12-20 at `001af1204d`. Methods: every `rust/**/*.rs` line outside tests and comments that holds a string naming
`specs/`, read file by file (a test is a file under `tests/`, a module declared under `#[cfg(test)]`, or an inline test module);
`git grep` for the scripts and the Makefile; `make open-features` and each feature's `- [ ] T` lines; `git log develop --no-merges
--since='7 days ago'` (3,164 commits, 1,758 of them under `specs/` alone).

**1a. The one lookup** (T02) is a module of `l7r_records::features` (`rust/guard/shared/records`): guard and gate both build on
that crate, and `feature_dirs`, `features`, `tasks::blobs` and the task map's reader stand in it. It answers from a working tree or
from a revision (`staging`, a batch's commit), since some callers read git and not the disk. The names are a proposal:

| call | gives | takes the place of |
|---|---|---|
| `feature(at, word)` | one directory, none, or every match: the caller says which | the `read_dir("specs")` with a `<n>-` prefix in each caller, and `tick::spec_dir` |
| `features(at, open, closed or all)` | the directories, in number order | each listing of `specs/` |
| `file(at, word, name)` | a file inside a feature, by number and name | `specs/<name>/<file>`, and the constants naming one feature's file (312's `kept.jsonl`, 328's `audit/`, 463's `migration.md`) |
| `task(at, word)` | a task's line and the file it is in, or its own file; the task map followed | the readers of `tasks.md` and its parts |
| `read(path)` | the feature or standalone task a path names, the file in it, open or closed; no disk read | `strip_prefix("specs/")` and the like on a changed path |
| `pathspecs(name)` | git's pathspecs for one file of every feature, both layouts | `specs/*/tasks.md` |
| `home(kind)` | where a new feature or task is written | the paths `claim` and `task-add` build |

`word` is `498`, `F498`, a directory name, `S123`, `F494.T12`, `494 T12`, or an old or new path. The shell and the Makefile ask the
same through one gate command, which takes a word or a list of changed paths on its input. A message prints the number, not a path.

The 518 lines by what they do: a directory built 90, features listed 59, git read 36, a pathspec 28, a changed path read 103, one feature
named 21, words or a path built to be printed or passed on 181 (observed 2026-12-20, method: the script above, each line sorted by its form).

**1b. The callers.** They are 518 lines in 234 files (observed 2026-12-20, method: the script above). Another 254 lines in 110 files (observed 2026-12-20, method: the script above) name `tasks.md`, `plan.md`, `spec.md` or `request.md`
inside a directory already found: they need no change here, and those that read tasks are T07's. Fourteen crates
stood in no task's group (observed 2026-12-20, method: the script above); they go to T03.

| task | lines | files | crates |
|---|---|---|---|
| T02 | 26 | 11 | `shared/records`, the lookup's own crate, whose functions the others call |
| T03 | 194 | 96 | land 77, reviews 35, lane_batch 20, arbiter 15, cohort 12, record 7, lane_dispatch 5, pages 4, owed 3, ci 2, lane_tier 2, tree 2, uncited 2, archive 1, core 1, downloads 1, lane 1, lane_base 1, lane_watch 1, research 1, trials 1 (observed 2026-12-20, method: the script above) |
| T04 | 189 | 81 | task 52, plan 32, checks 29, measure_time 19, author 18, measure 18, measure_session 14, claims 7 |
| T05 | 109 | 46 | `shared/queue` 48, session 33, `shared/hooks` 12, run_state 6, tree_rules 6, `shared/lane` 4 |

- `bundle` names only files of a directory it is given. `pool`, `registry`, `rustc`, `lane_runner` and `shared/base` have no caller.
- `downloads`, `lane_dispatch` and `lane_watch` do not depend on `l7r_records` yet: T03 adds the line to each `Cargo.toml`.
- T05 also has the Makefile's three recipes that list `specs/$(F)-*` (`record found` twice, `use-feature`), `review-gate.sh`,
  `sync-with-main.sh`, `take-tip.sh` (its Python patterns) and `pull-queue.sh`. `last-run.sh` names `specs` whole and stays.
- `.gitattributes` gives `specs/*/` files their merge rules and can ask no lookup. T05 writes those for `tasks.md`,
  `plan-review.json`, `arbiter.jsonl`, `claims-carried.jsonl` and `noted.jsonl` by the file's name alone, which matches at any depth;
  no file outside `specs/` has one of these names. The rule for `specs/*/tasks/*.md` stays until the parts go (T14).
- Two `Cargo.toml` `reads =` lines (claims, tree) name 463's `migration.md`, and 672 lines of `docs/settings/` name a path under
  `specs/`, 586 of them keys of `md-size-baseline.jsonl` (observed 2026-12-20, method: `git grep -c`): T12 moves them, and its keys there become numbers too.

**2. The open features: 40.** General, whose tasks become standalone: 489 (34 open tasks), 490 (57), 492 (50), 493 (50), 494 (59),
495 (35), 497 (34): 319 tasks. 477 and 485 are general too and hold only the GM's review box, so nothing of theirs moves but the
directory. Real, 31, whose tasks become files in their own `tasks/`:

- with open tasks: 417 (29), 444 (15), 452 (18), 454 (5), 476 (26), 478 (3), 480 (6), 483 (5), 486 (2), 487 (9), 488 (10), 491 (6),
  496 (10), 498 (16): 160 tasks. 452 and 478 hold another feature's leftovers, but a fixed list with an end, so they are real.
- with none: 346, 348, 353, 357, 369, 380, 381, 382, 384, 385, 413, 455, 456, 457, 458, 459, 460. 385 and 413 hold the GM's box.

The GM's review box has no task id and is no task: it stays in `tasks.md`. 21 closed features still show 178 unticked task lines;
they are closed text, left as written, so T12's count of open tasks reads open features alone (479 today).

**3. Fast-changing status still in git** (T08), commits of the seven days to 2026-12-19:

| what | commits | where instead |
|---|---|---|
| `queue.txt`: 55 commits, by day from 12-13: 4, 5, 12, 12, 2, 10, 10 | 28 added an entry, 13 changed waits, 9 files, 5 added a closing half, 2 took one out (observed 2026-12-20, method: `git log` above, each commit's lines compared by a script) | split as below |
| - an entry's place | in the 28 | the run list (`pool-hold.json`) or `pool-priority.json`, which already order tasks; with neither, the scheduling policy |
| - a second line, saying the build half is in | 5 | the pool's log (`builder-pool.log`), whose `done` line says it |
| - `waits=` naming `GM`, `session` or a lane batch | in the 13 | a hold (`pool-hold.json`) that keeps the condition, so the tool still ends it when the question is answered or the batch lands |
| - `waits=` naming a task; `alone`; files and crates; kind, jobs, measures, load, procedure; the note | the rest | stays in git: what the task is. Its header and text (T06) |
| `builder-policy.txt`'s lines naming a feature (`491 first`) | 3 to the file, 1 of them an order | beside the run list, with the GM's words. The `class` lines are rules and stay |
| a spec's Status `ON HOLD ... until feature <n>`, read by `make task-start` | 0; 384 alone has it | a hold naming the feature |
| `SET DOWN` written into a task's line by hand | 0; 417 T55 alone | a hold; the ruling stays in `arbiter.jsonl` |

Outside git already: who works a task (`builder-pool.json`, `task-marks/`, `task-starts.jsonl`), holds, the run list and the priority,
set-downs, the lane's log and hold, the ids given (`task-ids.txt`), a tree's current feature (`.tooling/feature.json`). Not status, and
they stay: a tick or withdrawal, a verdict, a ruling, a tag such as `[bugfix]` (what kind of task it is; to raise one task for now is
`make prioritize`), and the pool's settings in `switches.json` (17 commits, observed 2026-12-20, method: `git log` above). T08 changes the `queue` and `task` crates that T04 and T05
change, so it is worked after both.

**4. What a filing writes today, beyond plan D1's table.** 433 filings in the seven days, each the two shared files, then a second
commit laying it onto `develop` (580 of those, withdrawals and rows among them).

| written | by | instead |
|---|---|---|
| `tasks.md` and `plan.md`, or a part of each | `make task-add` | the task's own file (plan D1) |
| a new part, the lists in `tasks.md` and `plan.md`, `archive/` with its `index.json` and `INDEX.md` | `make file-staged`, rolling a full file over: 137 commits (observed 2026-12-20, method: `git log` above) | nothing: a filing makes no shared file longer. What is left to roll over is an edit's, through `staging` |
| `queue.txt` | `make task-add` for a process-decision conversion; `make queue-add` by hand | the task's header |
| a note under an open task's box | `make task-add FOLD_INTO=` | an edit of a task that stands: through `staging` |
| the GM's words added to `request.md` | the session | for one task, its file's text; words on the feature are an edit, through `staging` |
| `specs/task-map.tsv` | `make task-move` alone | stays; a move is no filing |
| an ident's `refs.json` | no filing since 495 T45 | nothing |
| the new feature's `request.md`, `spec.md`, `plan.md`, `tasks.md`, `plan-review.json` | `make claim` and the spec-cycle | stay: all new, in the feature's own directory |
| the old feature's `**Successors**` line | a successor claimed at the task cap | stays, a commit of its own through `staging`; the new spec already names its `**Predecessor**` |
| the review ledger's rows; the reviewer notes and `coverage.jsonl` | the spec's reviews; a note that led to the feature | stay, a commit of their own through `staging`, never in the filing's |

So T16's test of a filing (only new files, each a new task's or in a new feature's directory) holds once T07 and T08 stand and a new
feature's commit leaves the rows of the `**Successors**` line and of the ledger out.

### T01 Approach (checklist part A)

1. **The goal, in the world.** Each builder of 498 starts knowing which lines, features and files are its own, and no two change one crate at once.
2. **The constraints.** FR-006, FR-008, FR-013 and FR-014; plan D1 to D4.
3. **Where each comes from.** G: request.md, "tasks stay in git, fast-changing status does not", and a feature's task a file of its own. O: the counts above.
4. **Do they describe the world here?** They are read from this repository's own lines and commits, at the commit named above.
5. **The order.** After 495 T45, before every other task of 498.
6. **The exits.** Green: each of the line's four lists stands above with its method. Red: a list that cannot be made is recorded and the task set down, ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing, documents alone.
9. **Done, measured.** The groups' lines sum to the whole, and no crate stands in two of T02 to T05's groups.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a: nothing is placed.
12. **Before any fix.** Before it, T03 to T05 named no group for fourteen crates (observed 2026-12-20, method: the script above), and T04 and T06 could be handed out together though both change the `task` crate.

### T01 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The callers by crate: 1b. The general and the real features with their open tasks: 2. The status in git with its commits: 3. What a filing or a claim writes: 4.
2. **The population and the share sampled.** Every Rust line outside tests that names `specs/` or a feature's file, 772 (observed 2026-12-20, method: the script above), the path lines among them read; every such line of the scripts, the Makefile, `.claude/` and `.gitattributes`; every open feature; every commit under `specs/` alone in the seven days, sorted by file and subject, and those to `queue.txt` by the lines they changed. Not counted: the tests' own lines, which go with their crates, and the references in documents, which T12's dry run counts.
3. **What it must run before.** Every other task of 498 waits for it; it waited for 495 T45, which is on `develop`.
4. **What is left and where filed.** Nothing left. The lines of T02 to T06 carry what the count changed; the rest is read here by T08, T12 and T16.

<!-- plan-archive: archived 2026-12-20 -->
### T02 (the one lookup of a feature or a task by its number)

- **Approach**: `l7r_records::features::lookup` (`rust/guard/shared/records`), T01's table 1a built as it stands there: `feature`,
  `features`, `file`, `task`, `read`, `pathspecs` and `home`, each asked of a working tree or of a revision. It reads today's layout,
  the new one and a tree that holds some of each. The shell asks `l7r-gate find`.
- **D1, one answer or a reason.** A lookup returns the one match, or why there is none: in no known form, nowhere, found twice (with
  every match), or a revision git cannot read. The first match is never taken. An unreadable revision is not told as "nowhere", since
  a caller would then make the feature again.
- **D2, a name before a number.** A directory's whole name is matched first, so it tells apart the features that share the number 196, and a name that stands nowhere
  is read by its number, which is how an old path is taken.
- **D3, open or closed.** In the new layout the folder says it. In today's, the state rule does; at a revision it has the Status line
  and the ticks alone, so a feature whose one open box is the GM's is open there: its close check reads a working tree.
- **D4, where a new feature goes.** The new layout as soon as one feature stands in it, else today's. A standalone task goes to
  `open/standalone-tasks/` from the first, since they are filed before the move.
- **D5, the task map takes a standalone id.** `494 T12`, tab, `S118`: T12 writes such lines, and until the map's one reader takes them a
  single one would make the whole map read as moving nothing.
- **D6, the gate command's exits.** 1 nowhere, 3 twice, 2 a usage error or an unreadable revision, so a script can tell a missing feature
  from an unclear one. `--paths` reads changed paths on its input and prints name, own path and file.
- **D7, the crate's own callers.** Each that builds or reads a path asks the lookup. Left: the task map's own path, the pattern that takes
  all of `specs/`, and the spec root handed to `feature_dirs`, whose callers are T03's and T05's. The list of a conversion's own
  records is still written in today's form, having no tree to ask; its test takes either.
- **D8, two wordings.** A new part of a split file opens "of feature 498-...'s tasks.md" in place of a path, and a running plan review is
  named so too. The write-back's message keeps the path where the plan stands, since it is the argument of the command it gives.
- **Not here**: `Series::is_part` still takes any `.md` in `tasks/`; plan D1 gives the narrowing to T06.

### T02 Approach (checklist part A)

1. **The goal, in the world.** A tool given 498, `498 T06`, `S123` or an old path acts on the same thing before the move, during it and after it.
2. **The constraints.** FR-006; FR-001 and FR-002's forms; plan D1 and T01's 1a; FR-010, the old layout read until the move is everywhere.
3. **Where each comes from.** G: request.md, "we probably shouldn't be doing that", of a path that breaks when a file moves. O: T01's count.
4. **Do they describe the world here?** Every lookup test asks a tree and its commit and holds the two answers equal, on a fixture of each layout and of one half moved.
5. **The order.** After T01; before T03, T04 and T05, whose callers ask it, and T06, whose files it finds.
6. **The exits.** Green: the crates' tests, and the crates built on them compiled. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures' references found alike in each layout, from the tree and from the revision; on this repository, of its
   9,202 task ids two stand on two lines (147's T10 and 463's T76, both truly given twice); asked of 233, those two among them, the
   command found every other one and named those two as found twice (observed 2026-12-20, method: a script that read every task line
   under the spec root and asked `l7r-gate find` for each 40th id and each repeated one).
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a: nothing is placed.
12. **Before any fix.** n/a: a new operation, no defect.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

