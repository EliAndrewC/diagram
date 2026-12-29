## Which branch the guards run from (2026-12-07, 477 T45)

- **Weighed**: `main`'s guards, kept until a promotion, against `develop`'s, where the work is. 477 T33, T37 and T38 had waited behind a
  stall of 2 h 40 min.
- **Taken**: `guard_from_develop`, for now, until the process review rules. The GM's words are in
  `specs/503-top-level-tidy/rulings-2026-12-07.md`, RN-101. The guard binary had come from `develop` since 464 T62.
  Answers RN-101 with `guard_from_develop`. Answers RN-116 with `guard_from_develop`. Answers RN-183 with `guard_from_develop`.
- **Taken**: `crash_falls_back` and `failed_build_falls_back`, at about 0.6 ms a call for reading the input first.
  Answers RN-116 with `crash_falls_back`. Answers RN-183 with `crash_falls_back`. Answers RN-183 with `failed_build_falls_back`.
- **Rejected**: the wrapper from `develop` too: nothing then stood between a broken wrapper and every session's calls.
- **Rejected**: the last good build of `develop` answering while a build stands failed, as it had until then: the task asked for `main`'s.
- **Reopens**: the process review taking the guards back to `main`; or a wrong block of a `develop` guard that locks sessions
  out.

## A log entry with a name waiting, or a decision (2026-12-22, 503 T42)

- **Weighed**: the entry left in `docs/process/process-decisions/part-10.md`, which had proposed this name, against a decision the wrapper
  cites.
- **Taken**: a decision (503 request.md, 2026-12-22). It is still the interim ruling; the review the GM named has not been held.
- **Reopens**: that review.
- **Measurements**: how often `main`'s guard answered for a crash
  - `2026-12-22T22-18-38Z`: 8 crashes on 2026-12-22, each an exit 101, a panic; 2 before a Bash call and 6 after an Edit

## The scripts around the guard (2026-12-24)

- **Weighed**: `main`'s scripts, as since 477 T45, against a copy kept with `develop`'s build. `main` stood still while validation was
  off, so sessions ran its old scripts. The GM's words are in `docs/process/process-decisions/part-10.md`; no feature or task records
  them.
- **Taken**: `shell_from_develop`, in place of `wrapper_from_main`. A copy that fails its check leaves the last good build's scripts
  standing. Answers RN-101 with `shell_from_develop`.
- **Rejected**: the launcher running the guard with no script between: a change to the dispatcher on `develop` would then
  reach no session.
- **Rejected**: `bash` for the kept dispatcher: a hook call then took 10.8 ms of CPU against 10.3 before the change
  (`docs/process/process-decisions/part-10.md`, its Cost line, 2026-12-24).
- **Reopens**: a kept script that passes its check and still locks sessions out, or the review that the first entry names.

## One copy for every call (2026-12-24)

- **Weighed**: each tree that is no builder's compiling the tools where its code differs from `develop`'s, as it had, against `develop`'s
  copy for all of them. The coordinator's tree alone had built 46 times, 246 minutes, in 36 hours
  (`docs/process/audits/build-slot/part-8.md`, 2026-12-24; no source says how it was counted).
- **Taken**: `guard_from_develop` for every call and for the gate's tools, on the GM's words of 2026-11-29 to 2026-12-24, which stand in
  the comment on `tools_which` in `scripts/hooks/lib/tool-source.sh` and in commit `49f94c5abc`; no feature or task records them. Those for a
  builder's tree are in `specs/503-top-level-tidy/rulings-2026-12-23.md`. A copy older than the code of the tree it runs in says so in one line.
- **Taken**: `failed_build_falls_back` gives the last good build of `develop`, in place of `main`'s guard, which had to be compiled.
- **Taken**: `crash_falls_back` gives another kept guard, else the last one the tree has, in place of `main`'s guard (commit `49f94c5abc`):
  no hook compiles.
- **Rejected**: the tree's own build where a reader is older than the data it reads (477 T72): it is a second place that compiles, and
  the line names the setting that asks for it.
- **Reopens**: a record misread by an older copy and acted on, or more than 5% of the last 200 landed tasks landed while
  `develop`'s last build stood failed (a GUESS).

## A failed build of the tools opens a repair (2026-12-23, recorded 2026-12-25 by 528 T48)

- **Weighed**: a compile check kept in the promotion, or a failed refresh after it that reaches somebody as blocking work.
- **Taken**: `failed_build_opens_repair`, from commit `e303837123`. The GM's words stand in `docs/process/audits/tools-red-repair.md`; no feature or
  task records them.
- **Rejected**: the compile check in the promotion: a break there reaches `develop` and not `main`, and validation enforces more before `main`
  (the GM, `specs/503-top-level-tidy/rulings-2026-12-23.md`). Of 16 failed builds from 2026-12-20 to 2026-12-23, 12 were one break of two
  tasks that crossed (`docs/process/audits/tools-red-repair.md`).
- **Rejected**: an ident of its own, or `TOOL_BUILD_SHARED_BY_CONTENT`, for this rule: it is owed only because `failed_build_falls_back` lets
  the work go on, and changing either would mean weighing the other again.
- **Reopens**: repairs opened by `failed_build_opens_repair` past 5% of the last 200 landed tasks (a GUESS); the compile check in the
  promotion is then weighed again.

## A command the kept copy does not know, in promotion (2026-12-24)

- **Weighed**: the check tree building its own tool for such a command, as commit `a209f79190` had left it; a red; or the command left out
  and counted. In the 36 hours before that commit the check tree had made 60 builds, 156 minutes
  (that commit's message; no source says how it was counted).
- **Taken**: left out, named in one line and counted (`guard_from_develop`), on the GM's word that promotion has no compile check (commit
  `2995c0a386`; no feature or task records it). No such command had come up since `a209f79190`, by the message of
  `2995c0a386`.
- **Rejected**: the build: it is a second place that compiles.
- **Rejected**: a red: no source gives a reason.
- **Reopens**: a fault validation finds in a command that promotion left out.

## The Rust tests are the command left (2026-12-25, 527 T06)

- **Weighed**: with `guard_from_develop` alone, a batch whose `rust test` the kept copy does not know reaches `develop` untested, and the
  next batch, which tests what changed since `develop`, never tests it. Found by reading the code; no batch is known to have met it.
- **Taken**: `left_tests_run_next`: the session told, the batch not held, the next batch testing from before it (527 T06).
- **Rejected**: holding the batch, or compiling the tool there: 527 T06 rules out both, as the entry above does the build.
- **Rejected**: the same for a lint or a hook suite left: promotion's setting, `rust-changed`, runs neither.
- **Reopens**: promotion's setting names another check that tests only what changed since `develop`.

## A guard past its memory bound (2026-12-26, S1833)

- **Weighed**: a guard with no bound, as it had been, against one that ends by itself; and, once ended, the call passed, blocked or
  given to another kept guard.
- **Taken**: `over_bound_passes`: 500 MB, a GUESS.
- **Rejected**: `ulimit -v` in `scripts/hooks/l7r-guard.sh`, as the task proposed: the watchdogs, suites and builds a guard starts would
  inherit it.
- **Rejected**: another kept guard asked, as `crash_falls_back` has it: the second copy grew past the first on the same input.
- **Rejected**: a block: a fault that grows at every event would stop every session.
- **Reopens**: a `past-bound` entry in the guard log on a call a guard should have refused, or one on a call whose reading had no fault.

## A crash goes to the develop build before the live one (S94)

- **Weighed**: the main checkout's copy asked at once, as `scripts/hooks/l7r-hook` had it, against an earlier kept build of `develop` first.
  The main checkout stood at 2026-12-21 on 2026-12-25 (S94), while validation was off.
- **Taken**: `crash_falls_back` asks the newest kept build whose guard is another program, on RN-259, the tools built in one place alone
  (S94).
- **Rejected**: every kept build asked in turn: an input that crashes one may crash each, and the call waits for all of them.
- **Reopens**: a `develop-crashed` entry in the guard log where the build before crashed too.

## Where the tools are still compiled outside `develop`'s refresh (2026-12-27, S2249)

- **Weighed**: each place that RN-259 names or that `tests/hooks/test-one-build.sh` lists, changed, filed or kept.
- **Taken**: `guard_from_develop` as it stands. Promotion's tree and the coordinating session's compile nothing since 2026-12-24. A
  builder's tree builds a tool that its task changes, by the GM's words of 2026-12-23. The map-drawing programs are still compiled in each
  tree that runs them: filed as S1416, for when map work resumes, and put to the GM as an exception until then.
- **Rejected**: the drawing programs converted now: no tree built one in the 24 hours before, map work being off.
- **Reopens**: a build of a drawing program in a tree while S1416 is open and map work is on.

## A tree's own old build gives way to a newer kept one (2026-12-28, S1974)

- **Weighed**: a call that takes a build as it stands running the tree's own binary however old, as it had, against the kept build where that
  is the newer. A tree's binary of 2026-12-22 ran a merge driver on 2026-12-26 that looked for the review ledger where it no longer was;
  the merge fell back to git's union, which wrote a row twice.
- **Taken**: `guard_from_develop`, unchanged: the kept build, where the tree's own is stale and older than it.
- **Rejected**: the kept build always: an own build made since may hold the change the tree is trying.
- **Rejected**: the build that the lane's runner names, taken by every call: it would pass by the check that a kept build knows the command.
- **Reopens**: a record misread by a tree's own old build, or a call whose tree's own newer build was passed over.

## The running build is named, and moved by one command (2026-12-28, F532.T33)

- **Weighed**: hooks and commands following `develop`'s newest good build within minutes, as `guard_from_develop` has had it since
  2026-11-29, against one build that stays until we move it, which 532 FR-024 asks for once several projects share the tools.
- **Taken**: `running_build_named`: a link beside `good`, moved by `make running-build` alone. `develop`'s refresh goes on beside it.
- **Taken**: with none named, the newest good build runs, as before. Until the move the tools' own repository is the only project, and
  its fixes are to reach every session in minutes. The move (F532.T40) names the first.
- **Rejected**: a build named as this lands: each fix of a tool would wait for a move made by hand, with no other project to protect.
- **Rejected**: a builder's tree held to the running build: it tries a change of the tools, which that build lacks.
- **Reopens**: a build that ran in place of the one named, or a fault mended on `develop` that stood for a day because nobody moved the
  running build.

## The running build holds what another project's commands read (2026-12-29, F532.T39)

- **Weighed**: a further attempt after F532.T33, not enough because its tests stood in for a project without `scripts/`, and none existed. On a
  copy of the map project, `builder-done` found no `last-run.sh` in the kept build, and nothing there held the tools' crates, agents or guides.
- **Taken**: `running_build_named`, unchanged: a kept build holds all of `scripts/gates/`, and the one that is named also its commit's source.
- **Rejected**: the source beside every kept build: it is about 100 MB, and only the named one is read by another project.
- **Reopens**: a command of another project that finds a file missing in the running build.

## Another project's own programs are built on the running build (2026-12-29, S2833)

- **Weighed**: a further attempt after F532.T33 and F532.T39, not enough because no other project had programs to build then: the refresh read the tools' own `develop` alone, so
  in the map project's copy `make switches` and `make canon` were refused, and a listed line named a launcher that project has not.
- **Taken**: `running_build_named`: a place for each project under the shared tools, built from its own `develop` on the running build's source.
- **Rejected**: one place for all projects: two would take turns at one checkout and one target.
- **Rejected**: built on `develop`'s newest tools: the running build starts them, and its source is the only one kept.
- **Reopens**: a project's program that answers by older code than its `develop`, or than the running build, an hour after the move.

## The map project's own code asks the running build (2026-12-29, S2841)

- **Weighed**: a further attempt after F532.T39, S2834 and S2833, not enough because they mended the recipes, the lists and the builds, and left 16 places in the map project's code
  that started the tree's own launcher. Read in the code; no such project stands yet.
- **Taken**: `running_build_named`, unchanged: those places ask `l7r_os::kept_build`, and a kept launcher is told the tree it is asked about, not the main checkout that a hook names.
- **Taken**: a tree is known for the map project's by `rust/phases`, no longer by the launcher, so its freeze under review holds there too.
- **Rejected**: a launcher of its own in the map project that hands on to the running build: a copy to keep in step in each project.
- **Reopens**: a guard or program of the map project that passes a call by for want of a launcher, or answers for another tree than it was asked about.

## A builder's edit of another project's program is what runs there (2026-12-29, S2842)

- **Weighed**: a further attempt after S2833, which left it: the running build's launcher built in no tree but its own, so a builder who edited
  a listed program was answered by `develop`'s. Seen in a fixture: `tests/hooks/test-project-tools.sh`, part 4, on the scripts before this.
- **Taken**: `running_build_named`: the launcher builds for the builder's tree by the rule of the tools' own project (`tools_side_mine`), on the
  running build's source, in the tree's own target.
- **Rejected**: an edit of a crate that the program only builds on builds it too: the tools' own project does not, and its tests try the change.
- **Reopens**: a builder's edit of a listed program answered by other code than the tree's.

## The recipes find the tools by one variable (2026-12-29, S2834)

- **Weighed**: a further attempt after F532.T33 and F532.T39, not enough because they put the scripts into the running build and left the recipes calling
  the tree's own: in the copy of the map project each of 423 recipe lines named a `scripts/` that was not there.
- **Taken**: `running_build_named`, unchanged: `TOOLS_AT` is this tree, or what a project's own Makefile names before it includes the tools' one.
- **Taken**: a project's own targets stand in the files its `scripts/make/project.mk` names, and their `.PHONY` names with them: left in the
  tools' Makefile, `make pool-index` in a project without that target ended 0, having run nothing.
- **Rejected**: the four files included with a dash, so that a missing one is passed over: a target gone in silence is the fault the reader of the
  Makefile was built against.
- **Rejected**: the hand-in always by `TOOLS_AT`: in this repository that is the builder's own tree, whose launcher its work may have changed.
- **Reopens**: a recipe that starts a script of the tree's own which a project without tools lacks.

## Another project's drawing engines are built in its own tree by the running build (2026-12-29, S2843)

- **Weighed**: a further attempt after S2833, S2834, S2841 and S2842, not enough because S2833 left the two engines to the project's Makefile while its recipes, and the program that
  draws the maps, asked the running build for them: each was sent to the other, and no map was drawn.
- **Taken**: `running_build_named`, unchanged: asked for an engine, the running build's launcher is that of the project's tree, and builds it there as a tree of ours does.
- **Rejected**: the engines kept in the project's place under the shared tools, as its other programs are: a tree that edits an engine is to draw by its own code.
- **Rejected**: a recipe of its own in that project's Makefile: the generation cache asks the launcher, not `make`, and would need a second answer.
- **Reopens**: a map of the map project drawn by an engine of other code than its tree's, or not drawn for want of an engine.

## The factory's own code asks the running build (2026-12-29, S2844)

- **Weighed**: a further attempt after S2841, not enough because it mended the map project's code and filed the factory's: the lane, the hand-in, the filings and
  nine guards started the launcher of the tree they work on. Read in the code; no such project stands yet.
- **Taken**: `running_build_named`, unchanged: they ask `l7r_os::kept_build`, and the guards' askers take a tree and no script. A lane runner is told the coordinator's tree,
  not that of the builder whose hand-in starts it.
- **Rejected**: leaving out the call to tell the tree, since `make` and the hooks name one: theirs is the tree the command runs in, which is often not the one asked about.
- **Reopens**: a command of the lane, a hand-in or a guard in another project that does not start for want of a launcher, or answers for another tree.

## A kept build holds all of the tools' scripts, and they find each other there (2026-12-29, S2838)

- **Weighed**: a further attempt after F532.T33, F532.T39, S2834 and S2841, not enough because a kept build listed `scripts/`'s folders one by one and none of
  their tests ran a top-level script from one: in a project with no tools, `make land`, `backup`, `land-tooling`, `state-push` and `state-restore` would have
  ended with No such file.
- **Taken**: `running_build_named`, unchanged: a kept build holds all of `scripts/` (1.3 MB, `du -sh scripts`, 2026-12-29), and a tree with no
  `scripts/gates` is served the scripts kept beside the program or script that asks.
- **Rejected**: the four scripts added to the list: the next top-level script would be left out the same way.
- **Rejected**: the tools' scripts always, over the tree's own: in this repository a builder's tree tries its changes to them.
- **Reopens**: a command of another project that looks for a tools' script in its own tree.

## The factory's code asks the running build for its other scripts (2026-12-29, S2856)

- **Weighed**: a further attempt after S2844, not enough because it mended the launcher alone and filed the other scripts: a tree's last check, git's askpass helper, the
  guard on a review's round and a builder's stand-in `make` were each started from the tree worked on. Read in the code; no such project stands yet.
- **Taken**: `running_build_named`, unchanged: they ask `l7r_os::kept_build::script`; `last-run.sh` finds its own helpers beside it; the kept `l7r-guard.sh` answers for the
  project it is told, as the hooks' dispatcher does.
- **Rejected**: the callers of `sync-with-main.sh` and `take-tip.sh` with them: those scripts name the tree's launcher inside, and are S2861's.
- **Reopens**: a script of ours that another project's lane, hand-in or builder does not start, or that answers for another tree.
