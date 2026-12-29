<!-- Part 1 of feature 532-factory-own-project's plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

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

