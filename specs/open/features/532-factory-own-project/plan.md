# Implementation Plan: `karo`, the factory, sorted from the maps by a program, and new ties refused

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-28

## Summary

One new crate of the gate reads the committed lists - the sides, the hand placings and the words - and gives every file, process decision
and open task its side and its ties. `make split-count` prints the counts, and a step of `make builder-checks` asks the same code about the
lines a change adds. That is stages 1 and 2, built on 2026-12-28.

Stages 3 to 5, made smaller on 2026-12-28. The goal can do without the made-up examples in tests, the comments, and a rewording of the decisions and
documents written by hand, so none of these is a task. One script takes the names, paths and lookups out of the code that runs (T48), and one program does the
renaming (T38). In that part it is an overhaul, one change made many times over: its method is reviewed once, proven on one
package, then rolled out in batches with the compiler and the tests alone (D17).

A project keeps its names in its settings and hands over its own checks as programs to start, so that `karo` is built on nothing of the maps'. Every
lookup asks which project it is for, which lets one `karo` work on itself and one other project. The move comes first, on the GM's word, and a small
Python project proves it afterwards (D18).

## Rules Check

- **The historical grounding bookends**: N/A, nothing a generator asserts about the world changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, nothing on a map is placed, moved or removed.

## Decisions

<!-- plan-archive: T01 to T06 moved to plan-done.md, 2026-12-28 (feature 375 FR-044) -->
### D7 A project's settings are a folder, a file for each kind (T10, T20 to T27, T31, T35; FR-016)

`.settings/project/` in the project's own tree: `names.toml` for its folders, names, words and limits, then a file for each kind of thing it hands
over. One reader gives them, from the tree the command works in and when it runs, as D2 has it for the lists. A file for each kind lets several
builders fill them at once. Turned down: one file, which T21 to T27 would all edit.

### D8 What a project hands over is started as a program, never built in (T20 to T27, T60; FR-017)

`karo` starts each listed program with the event or the changed files on its input and reads its answer. One that cannot be started is said and
never taken as passed. The map project's own go to `rust/maps/`, a package for each task, whose place on the map project's side T20 sets once.
Turned down: code that `karo` is compiled with, since a Python project would then need Rust, and each project a `karo` of its own. The cost is one
more program started where a guard of the project's is asked; T21 measures it.

Each task frees packages of its own, tests included, so T21 to T27 and T60 go side by side once T19 and T20 are done:

| task | packages under `rust/` |
|---|---|
| T21 | `guard/src`, `guard/tree_rules`, `guard/run_state`; `check_rounds`, `set_down`, `records` and `os` of `guard/shared` |
| T22 | `checks`, `ci`, `rustc` |
| T23 | `measure`, `measure_session`, `trials`, `programs/measure` |
| T24 | `review_worlds`, `review_ledger`, `programs/reviews` |
| T25 | `arbiter`, `bundle`, `owed` |
| T26 | `cohort` and the `land_` packages |
| T27 | the `lane_` packages, `process_checks`, `programs/common` and `programs/rest`; `lane` and `queue` of `guard/shared` |
| T60 | `task` and the `task_` packages, `plan`; `lane_facts` and `tree_walk` of `guard/shared` |

A map module that two of these call is taken out by the later one to land. A package that is the maps' whole, such as `claims`, stays in its folder: its side is
told by the list, not by where it stands.

### D9 Which project is told by the tree, and two kinds of state are kept apart (T12, T31 to T34, T42; FR-021 to FR-026)

- A command run in a tree is for the project whose repository that tree belongs to. Where there is no tree, as in the scheduler, the project comes
  from the list of projects in `karo`'s settings. A task id without a project means the tree's; across projects it is written with its project.
- What is one project's (branches, queue, promotion, logs) stays in its own git directory, as now. What is the container's (compile slots, token
  budget, the running build) stands outside every project, once.
- The running build is one that `karo`'s own promotion passed. One command moves it, forward or back, and nothing else does.
- A free builder goes to the project with fewer at work, or to the other where that one has nothing ready (a choice, in the spec's Choices).

Until the move, this repository is the project `karo`, maps included. The move needs the least of this: the path of a project and the lookups (T42, T48 to T53), and
the running build (T33), which the map project's own small Makefile and hook settings start, since `karo`'s leave with it. Today a hand-in
from a tree without `scripts/gates/builder-green.sh` is asked for no green, and that script leaves too, so T53 has the running build's own ask for it. `karo` and the maps are then
worked in turns, as T42's setting says, until T31 works both at once and T32 keeps their promotions apart.

### D10 A file that holds both is split by what is general (T14 to T16, T18, T19; FR-018)

The general part moves to a factory package or page and its callers follow; the rest stays. The tasks leave the rows of
`.settings/split/by-hand.json` alone, since they would all edit that file; T30 takes them out.

### D11 Documents: programs mended, the rest left (T28; FR-019)

A page that a program writes lists only what is on its own side; T28 sees to it after the move. A page written by hand is reworded when it is next changed after the move, by whoever
changes it; T29, the first of 15 to 26 tasks (GUESS) for these, is withdrawn. Records are left as they are. Both are exceptions the spec states under
stage 3. A reader from another project has `docs/process/for-other-projects.md` (T45), in this repository, which is public already.

### D12 Python is proved by a sample that a command can make again (T13, T35 to T37, T54 to T59; FR-027, FR-028)

The sample's files stand in `tests/sample-project/`, and a command makes its repository in the container, with a bare one as its origin, so a
rebuilt container loses nothing. The repository's folder is under `/host-l7r-repo` and the sample's path a link to it (D16), so it waits for no
remake. All of it comes after the move.

T13 found that today a Python project's code would pass untested, with nothing said (`language-estimate.md`). So T35 comes first: the settings'
file for a build, the one form of answer, and code of a kind no setting knows refused. The other rows of T13's table are a task each, T54 to T59, but row
5, which T54 takes with T48's script: the names of the checks a builder is told to run are names like any other. T13 reckoned 10 to 15 tasks before the sample where
these are six, T35 and T54 to T58 (both GUESS); a builder who finds a row too large files the rest of it. The sample does not wait for T59, the build
folders, since a project that names none has none to sweep.

### D13 What is left to a count (T12, T30; FR-021)

How many lookups assume one project is T12's to say. Those a script can change, the path `/diagram` and the names of branches first, go through T48's script
in the same batches, so no file is gone through twice; the others are T53's. Where T12's estimate gives more than one task can hold, T12's builder
files the rest, and T39 waits for it.

**Mended.** D13 optional decisions: the third sort of process decision, one that a project pulls in only if it wants it, stays optional, as the
spec's Scope says. No task here builds it and nothing waits on it; a later amendment takes it up if the GM asks for it.

### D14 The move is tried whole on a copy, and takes the whole history (T38 to T41; FR-029 to FR-031)

`karo`'s repository gets a copy of this one's history as it is, and one commit there removes what is on the map project's side; here one commit
removes the factory's. Each also removes the other side's settings: the maps' go from `karo`'s repository, the factory's from this one. No commit gets a new id, so every id that a record names still holds, and nothing is rewritten. The history is 46,474
commits and about 460 MB packed, measured 2026-12-28 (`git rev-list --count HEAD`, `git count-objects -vH`). Turned down: a history cut down to the
factory's files, which gives every commit a new id. The maps' history therefore stands in `karo`'s repository too; the GM was told, and
leaves it to us (2026-12-28, about 8 PM).

The map project's packages are built on 24 of the factory's (`stage-3-estimate.md`, 2026-12-28), so its `rust/Cargo.toml` takes them from the running build's folder (T33). T39 writes that file, and the
map project's small Makefile, and shows that both repositories build. Where T39 meets trouble that changes the plan, or the price is running far past
what the GM was told (FR-036), it says so and the session stops for a talk with them.

The renaming is done by T38's program, on the copy first, then in the pause. What T38 finds left by hand is one
more task at most (GUESS), filed by its builder. T39 writes how to go back at each step.

### D15 What is asked of Host (T44; FR-022, FR-033)

No task changes the container. The session asks Host for one remake, done once with the GM's word, tonight if it can be, for the external drive and the project mounts
together. In the container made anew each project on T42's list is mounted at its own path, `/karo` and `/diagram` among them, with
`/host-l7r-repo` and the caches it mounts today. `/karo` is an empty folder until T40. How the drive is used is planned with Host, not here.
If the drive is wanted sooner, the container is remade for it then, and once more for the project mounts; the links are made again after the first.

T44 tries the new container as soon as Host has made it, with a task of `karo`'s, and T40 waits for that. It does not wait for the rest. The remake ends what runs in
the old container, so the session and Host pick the time; the trees are on the laptop and outlive it. That stop is the remake's, not the pause of FR-015.
The sample is added later by D16's link; its mount comes with the next remake after that, which the session looks at then (SC-015).

### D16 A project's path is a link until the next remake (T36, T42, T43; FR-032 to FR-035)

- A row of the list in `.settings/project/projects.toml` gives a project's path and its folder under `/host-l7r-repo`, so the factory's code names
  neither. Until the move `karo`'s path is `/diagram`. The setting beside the list says which other project is worked.
- One command adds a project: the folder where there is none, the row, and the link at the path. The project's mount is asked of Host with the
  next remake. Were it forgotten, the files are still on the laptop and the link is made again, so no check stands before a remake.
- While the path is a link, git reports the folder: `rev-parse --show-toplevel` and a work tree's `.git` file both do, tried 2026-12-28. One reader
  resolves a path before it is compared, and what mends T12's lookups uses that reader.
- After the remake the path is no link, and a work tree made before it still names the folder. So the reader takes either name of a row as the one
  project.
- The guards ask the same reader. Where the resolved place is in the folder of `karo` or of the project worked, the two rules of FR-035 stand aside, and
  the guards on the main checkout and on branches judge the place as if named by the project's path. A link to any other folder is judged by where it leads. T43 changes `HOST_REPO_NO_GIT_WRITES` and
  `GM_ASSISTANT_TREE_UNWRITTEN`, which refuse these today, and the root guide's sentence that forbids them, once T15 is done with that guide. It also changes
  `NO_LOCAL_BRANCHES.other_repository_passes`, which lets a branch through anywhere under `/host-l7r-repo`.
- The GM's repository lists its project folders in its own `.gitignore`, so a new one shows there as untracked until the GM adds it.

Turned down: a project made inside the container and copied out before a remake, which needs a check; the GM's link needs none.

### D17 The overhaul: names leave the code by one script (T48 to T53; FR-016, FR-020, FR-021)

T48's script is given a list: each name, path, or lookup, and the key in `.settings/project/` that holds it. In a package it changes the code
that runs and the tests that compare with that code together, since the trial T09, which changed the tests alone, saw 98 of 191 fail. Comments and made-up
examples stay. T48's first idea for the tests, to be settled there: a package's tests get a settings file of their own, holding the names they use, so
they compare as before in either repository. What the script cannot do, such as behavior made for the maps, it lists with why, and T53 does by hand.
T53 also builds and tests the factory's files alone in a copy, which shows the tests that read the maps' files, and mends them (FR-020).
It also has the running build ask for a hand-in's green where the tree lacks the factory's scripts (D9; FR-017).

T48 finishes one package alone: it builds, its tests pass, its ties are counted. That is the example and the trial. The GM needs no look at it (2026-12-28, about 8 PM), so where it is clean
the session goes on by itself. T48 says too what it cost; trouble that changes the plan, or a price far past what the GM was told, stops the work for a talk with
them (FR-036).

The batches T49 to T52 then go side by side, each on packages whose hand-over (D8) is done, so that no two tasks edit one file at the same time. T53 goes beside them: it takes
whole each file that holds a line the script cannot do, and the batches pass over those. Four batches is a GUESS, within 3 to 5.

**Exception, allowed by `spec-fidelity` on 2026-12-28: T49 to T52 owe no plan review and no rule check of their own.** They repeat what was
reviewed here and in T48, and change no rule. It covers only what the script changes; a line altered by hand is T53's. Each is checked by the compiler, the tests and `make builder-checks`, and its hand-in names this ruling in
`PLAN_REVIEW_OK=`. T48 and T53 are reviewed as any task.

The questions of `docs/process/question-lists/overhaul.md`, answered here for the feature:

**Figures.** measured 2026-12-28 (`make split-count TIES=words` and `TIES=paths`, on 76b89d69dd)

| # | answer |
|---|---|
| 1 | 1,166 words in 246 files and 436 paths in 105: at most 351 files, 15 to 25 tasks by hand (GUESS), 6 here. All of it is done, since `karo` cannot hold a name of the maps' and serve another project. What the tasks of D8 hand over goes with them |
| 2 | A fault in the script, or one any package would meet, counts. A line the script rightly lists for T53 does not. The trial is over when a package meets no fault that counts (GUESS) |
| 3 | T48's package. The GM waived the look: "I don't really feel like I need to review the results beyond that" (2026-12-28) |
| 4 | T48 runs the script over every package in a throwaway copy: lines changed, lines left, packages that then fail, one example of each |
| 5 | A batch runs as T48's package did: one builder, one work tree, the compiler, the tests |
| 6 | A fault is mended in the script, with a test, and T48 finishes another package before the batches start |
| 7 | `overhaul.md` beside this plan: a line for each task before the move as it lands, with its minutes and tokens and the running sum, which the session weighs then (FR-036); for a package or batch also lines changed, lines left, faults |
| 8 | A clean package, and the GM's "if you do some mechanical scripted transformation and find that it works, then great, keep doing it" |
| 9 | A fault that counts stops the batches: the builder tells the session, which holds the others. Redone at most: the batches at work then |
| 10 | T30's count. The script is deleted by T54, the last to use it |

### D18 What comes before the move (T18 to T60; FR-015, FR-022 to FR-031)

The GM put the move before the Python proof on 2026-12-28 and wants it that night, so a task stands before T40 only where the move fails without it:

- `karo`'s repository would not build: T18 to T27 and T60.
- Its code would name the maps, or look in the wrong project: T12, T42, T48 to T53, counted by T30.
- The map project could not be worked from there: T33, and T53 for the green a hand-in is asked for.
- The pause would hold steps not tried: T38, T39, T44.

After it, in `karo`'s own repository: what programs write (T28), two projects at once (T31, T32), a fault filed from another project (T34), the guards'
way through (T43, needed only for a project that is still a link), Python, the sample and the proof (T35 to T37, T54 to T59), and a map task (T41).

A builder waits for another only where it needs that one's work: T38 starts now, on a copy of what stands, and is run again by T39; T30 counts beside T39. The longest
row is five tasks, such as T20, T27, T52, T39, T40. What the order costs: a tie or a Rust habit that only the sample would show is mended in `karo`
once it is public, and the maps then take the newer build.

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 every tracked file given a side | FR-001 to FR-005, FR-007 | `make split-count` prints the files on each side and the unplaced; its total equals `git ls-files` | - |
| T02 every process decision and open task given a side | FR-001, FR-004, FR-005 | the same command prints both; the totals equal the decisions' directories and the open tasks | T01 |
| T03 the ties counted by kind | FR-006, FR-007 | the six kinds with their counts, the fifth as candidates, and each tie's file and line on request; `building_maps` shows as built on factory code, and `checks` as built on the research tools | T01 |
| T04 the unplaced placed and the fifth kind marked by hand, and the sort checked | FR-004 to FR-006, SC-001 | nothing unplaced and no candidate unmarked; 50 items drawn at random and read, with the number found wrong | T02, T03 |
| T05 stage 3 estimated | FR-008, SC-002 | the GM has the counts and, for each kind of tie, how it would be removed, in how many tasks and on what ground | T04 |
| T06 new ties refused | FR-009 to FR-014, SC-003 | a planted tie of each of the three kinds and an unplaced new code file refused; a clean factory change, one that uses `.map(`, a map change and an unplaced new document passed; a line naming maps refused when moved in from a map file, and passed when moved between factory files; a tie planted past the step named, with its commit, in one task filed first in the queue by the next `make pace` look; the step's row in `builder-steps.json` adopted by `builder-step-check` | T04 |
| T09 the trial on `review_owed` | FR-020 | how many ties a program changed rightly, how many needed reading, and what that makes of the 3 to 36 tasks (GUESS) | - |
| T10 the project's names in its settings | FR-016 | one reader; `rust/guard/shared/text` holds no name of the map project's | - |
| T11 the other crates' modules re-sorted by main use, filed by T09's builder | FR-005, FR-020 | the map project's modules on its side; the files with ties in tests and comments alone counted again | T09 |
| T12 the places that assume one project counted | FR-021, SC-010 | `make split-count` prints them, with file and line; their tasks estimated by package | - |
| T13 what is taken for granted of a language | FR-027 | each place listed, and the tasks a Python project needs | - |
| T14 `claims` split | FR-018 | the claims of process decisions in a factory package; the record's stay | - |
| T15 the map project's guides split | FR-018 | the root `CLAUDE.md` and six guides hold no factory rule | - |
| T16 its agents and decisions split | FR-018 | seven agents and three decisions hold none | - |
| T17 the page on the name | SC-007 | the three readings with their kanji, and which vowel is long | - |
| T18 the general parts of `record` and `pages` moved | FR-018 | no factory package uses either for them | T14 |
| T19 the general helpers moved | FR-018 | `units.rs`, `testkit.rs` and `glyph.rs` hold nothing general | T09 |
| T20 the list of what a project hands over | FR-017 | a listed program is started and its answer kept; one that cannot start is said | T10, T11, which edits the same list of sides |
| T21 the guards | FR-017, SC-014 | the map project's guards refuse as before, from `rust/maps/`; the time of a tool call before and after | T20 |
| T22 the checks | FR-017, SC-014 | the map project's checks run as before, from `rust/maps/` | T19, T20 |
| T23 the measurements | FR-017, SC-014 | the same figures, from `rust/maps/` | T20 |
| T24 the reviews owed | FR-017, SC-014 | the same reviews are owed, asked of the list | T19, T20 |
| T25 the arbiter and the bundles | FR-017, SC-014 | the same bundles, the maps' part from the list | T19, T20 |
| T26 what a landing asks | FR-017, SC-014 | the same changes refused, asked of the list | T18 to T20 |
| T27 the lane | FR-017, FR-020, SC-004, SC-014 | `make split-count TIES=dependencies` prints none of its packages, tests included | T18 to T20 |
| T28 the files that programs write | FR-019 | they name nothing of the map project's | T40 |
| T30 stage 3 closed by the count | SC-004, SC-010, SC-014 | no tie left but what the spec excepts; what is excepted shown apart by the program; no place in code that runs that assumes one project | T12, T18 to T27, T42, T49 to T53, T60 |
| T31 one scheduler, two queues | FR-022, FR-026, SC-011 | tasks of both projects at work at once; the other one changed by a setting | T40, T42 |
| T32 a promotion for each project | FR-023, SC-011 | a red in one, and the other lands | T31 |
| T33 the running build | FR-024, SC-012 | a tree of another repository runs it by its own Makefile and hook settings; it changes by one command alone, and says which build it is | T42 |
| T34 a fault filed from another project | FR-025, SC-012 | a task in `karo`'s queue, with the project and the build | T33, T40 |
| T35 the settings' file for a build | FR-027 | `build.toml` and its reader, the one form of answer; code of a kind no setting knows refused, not passed | T10, T13, T40 |
| T36 the sample project | FR-028, FR-033, SC-005, SC-015 | one command makes it in its folder and links its path, and its tests pass; no remake | T35, T42, T43, T54 to T58 |
| T37 the proof | SC-005, SC-011, SC-012, SC-015 | the sample's task landed beside one of `karo`'s, before any remake since the sample was added; the planted faults kept apart | T31, T32, T34, T36 |
| T38 the renaming made ready | FR-030, FR-031 | a renamed scratch copy builds and its tests pass; the program is run again on the copy T39 makes | - |
| T39 the move tried on a copy | FR-029, FR-031, FR-036, SC-013, SC-017 | two repositories on the machine that both build, the map project's on the running build, every item in one of them, neither with the other side's settings; a hand-in with no green is refused in the map project's copy; the steps, their times, the way back; the price so far and the trouble met | T33, T38, T49 to T53 |
| T40 the move | FR-015, FR-029, FR-030, SC-009, SC-013 | both repositories pushed, builders started again; the session runs it | T30, T39, T44 |
| T41 a map task on the running build | SC-006, SC-013 | it lands while a newer good build stands unused | T40 |
| T42 the list of projects, and a path resolved | FR-026, FR-032 to FR-034, SC-015 | a project added by one command while the container runs; asked by its path or its folder, before a remake and after, the reader names the same project | T10 |
| T43 the guards' way through | FR-035, SC-016 | a commit and an edit pass in a work tree of the project worked; one in `karo`'s main checkout is refused by its path and by its folder, a new branch too; one in `/host-l7r-repo/setting/`, in another folder, or through a link to either is refused as today | T15, T40, T42 |
| T44 the new container tried | FR-022, FR-033, SC-015 | `/karo` and `/diagram` mounted, files as they were left; a task of `karo`'s built and landed there, builders not yet paused | T42, and Host's remake (D15) |
| T45 the page for readers from other projects | `request.md`, the 7:50 PM section | what holds elsewhere, by subject, and apart from it what is this laptop's or this project's own | - |
| T48 the overhaul's script and its first package | FR-016, FR-020, FR-021, FR-036, SC-017 | the script run over all packages in a copy, with counts; one package finished alone, its tests passing; the price, and whether a talk is due | T12, T42 |
| T49 the first batch | FR-016, FR-020, FR-021 | the guards' packages but those that T18, T27 and T60 change, which are T52's, hold no name of the map project's; its line in `overhaul.md` | T21, T33, T48 |
| T50 the second batch | the same | the same for the packages no task of D8 or D10 changes, the shell scripts, workflows and make files | T48 |
| T51 the third batch | the same | the same for the packages of T19 and T22 to T25 | T19, T22 to T25, T48 |
| T52 the last batch | the same | the same for the packages of T18, T26, T27 and T60 | T18, T26, T27, T48, T60 |
| T53 the lines left by hand | FR-016, FR-017, FR-020, FR-021, SC-004, SC-010, SC-014 | T48's list is empty; the factory's files build alone in a copy, their tests passing; a hand-in from a tree without the factory's scripts is asked for its green | T18 to T27, T33, T48, T60 |
| T54 a builder's checks and the hand-in | FR-027 | they run what the project lists, and a brief names it; T48's script deleted | T35 |
| T55 promotion and its repairs | FR-027 | a red test of the sample's is named, and charged to its change | T35 |
| T56 kinds of file | FR-027 | what is code, a test or a package comes from the settings | T35 |
| T57 commands without a Makefile | FR-027 | a builder's commands work in a tree that has none | T40 |
| T58 the checks that read Rust | FR-027 | they run where they are listed, and none fails where there is no Rust | T35 |
| T59 build folders | FR-027 | read from the settings | T35 |
| T60 filing, brief, plan and tick | FR-017, FR-020, SC-014 | they work as before, the maps' part from the list | T19, T20 |

T29 is withdrawn (D11). T46 and T47, filed twice, were withdrawn too. T12 is at work; T18, T19, T20, T38 and T42 are the next that can start.
