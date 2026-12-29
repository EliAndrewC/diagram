<!-- Part 2 of feature 532-factory-own-project's plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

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

