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

## The sync and the take serve a project without our scripts (2026-12-29, S2861)

- **Weighed**: a further attempt after S2838, not enough because its test stopped at the push's first question of a stand-in gate: `take-tip.sh` named the tree's launcher, a kept
  launcher was not told the tree, GitHub main was asked of our repository, and the lane's two callers started the tree's own script.
- **Taken**: `running_build_named`, unchanged: each is mended, and `case_51` of `tests/hooks/test-sync-with-main.sh` runs sync-in, take and push with the real gate.
- **Taken**: such a project's GitHub is its origin's, read over HTTPS, since the origin may be the GM's own by SSH.
- **Rejected**: a setting that names the project's GitHub: the origin says it already.
- **Reopens**: a sync, take or push of another project that finds no script, answers for another tree, or reaches our GitHub.
