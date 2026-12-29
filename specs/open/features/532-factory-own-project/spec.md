# Feature 532: the software factory becomes a project of its own, `karo`, and the maps stay here

**Created**: 2026-12-28

**Status**: Draft

**Affects**: tooling

**Approved**: the GM, 2026-12-28, "yes please"

**Approved**: the GM, 2026-12-28, "I'd like to pull the software factory stuff we're working on now out into its own separate project and keep the map stuff here"

**Input**: `request.md`, "2026-12-28, 9:42 AM ET: the split proposed", approved in the section after it; one container for
several projects, "2026-12-28, about 7 PM ET: one Karo container approved, with Karo and one other project worked at a time", which governs over the
earlier sections on containers; a path of its own for each project and how one is added, the three sections before "2026-12-28, about 7:45 PM ET", of
which the third replaces the hazard and the check named in the second; a smaller stage 3 and what the public repository is for, "2026-12-28, about
7:50 PM ET: a smaller split agreed, and what the public repository is for", which governs where an earlier section differs

## Why

The GM, 2026-12-28: "I'd like to pull the software factory stuff we're working on now out into its own separate project and keep the map
stuff here", and "Something I'd like to prioitize this week, ideally starting today". The session answered with five stages, and the GM
approved them. The factory is the tooling that files, builds, checks, reviews and lands work. As a project its name is `karo`
(the GM, 2026-12-28: "I like `karo` a lot so let's go with that"); its side of the sort is still called "factory", as in the proposal.

## Scope

In: the five stages below, and `karo` working on itself and one other project in one container, which stages 3 to 5 need. Stages 1 and 2 are
built.

Out:

- The research tools: they stay with the maps, since they serve the research record.
- An estimate of stage 3 before stage 1 is done.
- Two or more projects besides `karo` worked at once: later (the GM, 2026-12-28: "I'm okay with only working on one project at a time, unless we
  are counting karo itself as a project").
- The container's own settings, its mounts, disk and memory: the Host session's to change on the GM's word. The plan names what is asked of Host.
- Setting `karo` up on another machine. The GM's sessions elsewhere read the public repository and carry its findings over; they do not run `karo`
  (`request.md`, the 7:50 PM section). A page for such readers is F532.T45's.
- A third sort of process decision, one that a project pulls in only if it wants it (the GM, 2026-12-20: "maybe just things that can get pulled
  in, you know?"). It stays optional: it may be added, and nothing here waits on it.

## Stage 1: draw the line

"Sort every file, rule and task into factory, map project or project settings, mostly by a program" (the proposal the GM approved). No such
list stands today. The session's counts that morning, on `staging`, were a first look: 96 of 98 Rust packages tooling, 61 of 297 process
decisions naming maps, research or the setting (`request.md`). The program's counts replace them.

- **FR-001**: A program lists every file git tracks, every process decision and every open task, those of open features and the standalone
  ones alike, and gives each exactly one of three sides: factory, map project or project settings.
- **FR-002**: Project settings are what `karo` reads to learn about the project it works on: its folders, names, words and limits.
- **FR-003**: The research tools are on the map project's side.
- **FR-004**: What the program cannot place it lists as unplaced, never guessing. A session places each by hand, in a committed file the
  program reads, with a reason. Stage 1 is done when nothing is unplaced.
- **FR-005**: An item that serves both sides is placed by its main use, and what it holds of the other side is counted as ties.
- **FR-006**: The program counts the ties, each with its place, by kind:
  - factory code built on code of the map project's side, the research tools included;
  - factory code that names a folder or file of the map project;
  - factory code that names maps, research or the setting in any other way. A word counts only where it means the map project's own, never as
    a programming term such as `.map(` or `HashMap`;
  - a factory process decision or document that names any of these;
  - a file, decision or task on the map project's side that holds factory rules or code;
  - code of the map project's side built on factory code. This kind is not to be removed: it shows what the map project will need from the
    fixed version of `karo`.
- **FR-007**: The program can be run again at any time on the tree as it then stands, so stage 3's progress is read from the same counts.
- **FR-008**: From the counts, stage 1 ends with an estimate of stage 3, given to the GM with them: for each kind of tie, how many there are,
  how they would be removed, the tasks that takes, and what the estimate rests on.

## Stage 2: stop new ties

"A check that refuses new factory code that names the map project" (the same proposal). Today nothing refuses it.

- **FR-009**: A check refuses a change that adds, to a file on the factory's side, a tie of any of FR-006's first three kinds. It names the
  file, the line and the word, and says that the name belongs in the project's settings.
- **FR-010**: A tie that stood before the change is not refused, so work on a file that holds one is not held up.
- **FR-011**: The check reads the sides and the words from the lists stage 1 commits, in the tree it judges, so the two never disagree.
- **FR-012**: A new code file the program cannot place is refused until it is placed; any other is listed as unplaced at the next count.
- **FR-013**: The check has no escape. Where a side or a word is wrong, it is corrected in stage 1's committed lists, with its reason, in the
  same change.
- **FR-014**: The check is shown to refuse a planted tie of each of the three kinds, and to pass a clean factory change, a factory change that
  uses a programming term such as `.map(`, and a map change that names maps. The planted text stands in a small made-up project in the
  check's tests, with lists and words of its own and none of the map project's, so the check does not refuse its own tests.

## Stage 3: remove the ties

"Names and folders move into each project's settings" (the same proposal). On 2026-12-28 the GM agreed to a smaller goal, "Yes, please do that.":
the factory's code that runs builds on nothing of the map project's and names none of its folders, files or words. What runs is all code but tests and
comments. The rest of the feature is then about 30 to 45 tasks (a GUESS), in place of 90 to 125.

Counted 2026-12-28 (`make split-count TIES=words` and `TIES=paths`): 1,310 lines in 274 files hold a word of the maps', with 67 different names, 25 of
which make up 84%; 450 lines in 110 files hold a path, with 238 names. The made-up examples in tests, 8,480 lines, and the comments, 1,215, stay.

- **FR-016**: The names, folders, words and limits of a project stand in that project's settings. `karo`'s code that runs reads them there, from the
  tree it is working in, and holds none itself.
- **FR-017**: A project gives `karo` a list of its own checks, guards, reviews and commands. `karo` calls what is listed and is built on none of
  it. Each one that runs on the map project's work today still runs on it.
- **FR-018**: A file on the map project's side that holds factory rules or code is split, or its general part moves to the factory's side.
- **FR-019**: What a program writes about factory decisions and documents names nothing of the map project's; it is mended in the program.
- **FR-020**: A name moves to the settings in the code and in the tests that compare with it, in one step. A factory test that is built on the map
  project's code, or reads its files, is mended too, since `karo`'s repository will hold neither.
- **FR-021**: Every lookup of a task, a path or a branch asks which project it is for. The places that assume there is only one are counted by a
  program and their work estimated first. They are then mended in the same pass as the ties, so that no file is gone through twice.

**Exception, agreed by the GM on 2026-12-28: made-up examples in tests, and comments, stay as they are.** No task changes them.

**Exception, proposed: decisions and documents written by hand get no task.** Each is reworded when it is next changed after the move. The proposal the
GM agreed to frees "what runs", and these do not run.

**Exception, allowed by `spec-fidelity` on 2026-12-28: records are left as they are.** 117,346 ties of the first five kinds stand in records of
finished work (`make split-count`, 2026-12-28, 299e883e95), and about 2,900 more in histories, audits, saved measurements, open tasks and open
features (`stage-3-estimate.md`). None of these is rewritten. The first four say what was done at the time; open tasks and features are work already
asked for, and close in their turn. SC-004 is read without them, and the program shows their number apart, which for histories, audits, open tasks
and open features it does not do yet.

## One container, several projects

The GM, 2026-12-28: "the karo project should just be the thing that we run, and that we probably should just have multiple different other projects
inside the karo container, where the karo scheduler can decide which ones it's working on"; approved the same day, "Yeah, that sounds good."

- **FR-022**: One `karo` container holds several projects, with one scheduler, one set of compile slots and one token budget for all of them.
- **FR-023**: Each project keeps its own repository, branches, queue, tests, promotion and settings. A broken promotion in one does not stop
  another's.
- **FR-024**: `karo` is itself one of the projects. The `karo` that runs is a good build, one that passed its own promotion, never work in
  progress. All the projects use that one build, and a newer good one takes its place only when we choose.
- **FR-025**: A fault of `karo`'s found while working on another project is filed as a task in `karo`'s queue. It says which project it was found
  in and on which build.
- **FR-026**: First step: `karo` and one other project are worked at the same time, and a setting says which other one (the GM, 2026-12-28: "we
  probably want to be able to be making karo fixes while we are also working on one other project").

- **FR-032**: Each project has a path of its own in the container: `/karo`, `/diagram`, `/gm-assistant` and so on. The factory's code names none of
  them and asks the settings. The maps' own code may go on naming `/diagram`; those mentions are no ties and no work.
- **FR-033**: A project is added to a running container by a link at its path to its folder under `/host-l7r-repo`, the laptop's shared folder (the
  GM, 2026-12-28: "when the container is rebuilt that just becomes volumed in. That seems elegant."). The next remake of the container mounts the
  folder at the same path. Nothing is copied, and nothing is checked before a remake, since the files are on the laptop from the start. The sample of
  stage 4 is added this way, so neither it nor the first work on another project waits for a remake.
- **FR-034**: `karo` resolves a project's path, links followed, before it compares any two, since git reports the real path while the path is a link.
- **FR-035**: For the projects `karo` is told to work on, and for those alone, the two rules that keep sessions out of `/host-l7r-repo`
  (`HOST_REPO_NO_GIT_WRITES`, `GM_ASSISTANT_TREE_UNWRITTEN`) and the root guide's sentence give way to edits and to the git writes the work needs.
  Every other rule of such a project holds at its folder as at its path: what is refused in its main checkout, or on its branches, by the one name
  is refused by the other. The GM's notes in `/host-l7r-repo/setting/` and every other folder there stay refused as they are
  today: every git write by a guard, edits by a guard in gm-assistant's main tree and in the GM's download list, and elsewhere by the root guide's rule. Tests show both, what passes and what is refused.

Until stage 5, `karo` and the maps share this repository and count as one project, `karo`. The other one is then stage 4's sample.

## Stage 4: prove it

"The factory run on a small, unrelated sample project" (the same proposal), in Python: the GM, 2026-12-28, wants "to be able to essentially do
what we're doing, but for a Python code base as well".

- **FR-027**: How a project is built, tested and linted stands in its settings. `karo` takes no language or build tool for granted.
- **FR-028**: The sample is a small Python project that has nothing to do with maps, with a repository, build, test and lint settings of its own. It
  is worked in the same container beside `karo`.

## Stage 5: move it

- **FR-029**: What is on the factory's side, its process decisions and open tasks with it, moves with its history to
  https://github.com/EliAndrewC/karo/. The map project's side and settings stay here. Nothing is pushed there before this stage.
  The history is copied whole, so past commits there hold the maps' files too; its files as they stand after the move do not. The GM is told this
  before the push, and can turn it down.
- **FR-030**: `l7r` and `diagram` in the factory's own names, 64,484 mentions (`make split-count`, 2026-12-28, records counted), are renamed in the same pause as
  the move, not before. The exception for records covers those in them too.
- **FR-031**: The move, renaming included, is first made on a scratch copy, so that the pause holds only steps already tried.

## Builders during the split

- **FR-015**: Builders work on through stages 1 to 4 and are paused for the move alone.

## Success Criteria

- **SC-001** (stage 1; FR-001, FR-002, FR-003, FR-004, FR-005): the list's totals equal the files git tracks, the process decisions and the open tasks, counted separately; none is
  unplaced or placed twice. Of 50 items drawn at random and read by hand, at most 2 are on the wrong side (both figures GUESS).
- **SC-002** (stage 1; FR-006, FR-008): the GM has the counts by kind and the estimate of stage 3.
- **SC-003** (stage 2; FR-007, FR-009, FR-011, FR-012, FR-013): from the day the check lands, a second run of the count shows no tie of the first three kinds that a later change
  added.
- **SC-004** (stage 3, what runs is freed; FR-002, FR-006, FR-007, FR-016 to FR-020): names and folders stand in each project's settings. The program
  counts no tie of the first three kinds in the factory's code that runs, none of the first kind in its tests, none of the fourth kind in a file that a
  program writes, and none of the fifth. What the exceptions under stage 3 leave is shown apart.
- **SC-005** (stage 4, proved; FR-002, FR-027, FR-028): on a small sample project in Python that has nothing to do with maps, in the same container
  beside `karo`, `karo` takes a task from filing to landing, with only that project's settings written for it and no change to `karo`'s code.
- **SC-006** (stage 5, moved; FR-024, FR-029, FR-030, FR-031): `karo` is in a repository of its own with its history. The map project uses a fixed
  version of it, the running `karo` (a good build, FR-024), and moves to a newer one only when we choose. A map task is built and landed on that version.
- **SC-007** (spec-wide) (stage 5, the name explained): the new project's page on its name holds all three readings of `karo` with their kanji: 家老
  (*karō*), a chief retainer; 火炉 (*karo*), a furnace; 過労 (*karō*), overwork. It says which vowel is long: the *o* of the first and third,
  not of the second. The GM, 2026-12-28: "we should add this subtlety and the third meaning to our notes and whatnot which explain the
  project name".
- **SC-008** (stage 2; FR-010, FR-014): the check's tests show each case FR-014 names, and a change to a file that holds a standing tie
  passes.
- **SC-009** (FR-015): no builder is paused for this feature before stage 5's move. The remake of the container (plan D15) is not such a pause.
- **SC-010** (stage 3; FR-021): with two made-up projects that hold the same task id and the same branch names, each command answers for the
  project it was asked about, and the count of places in code that runs that assume one project is 0.
- **SC-011** (stage 4; FR-022, FR-023, FR-026): tasks of `karo` and of the sample are at work at the same time under one scheduler. While a planted
  fault holds up the sample's promotion, one of `karo`'s lands, and the other way round. The setting changed to another project, that one is worked.
- **SC-012** (stage 4; FR-024, FR-025): a fault of `karo`'s planted in the sample's work is a task in `karo`'s queue, naming the project and the
  build. The running build stays the same while `karo`'s own work lands, until we move it.
- **SC-013** (stage 5; FR-029): after the move every file, process decision and open task that stood before it is in exactly one of the two
  repositories, on the side the program gives it. No push to `karo`'s repository is dated before the pause.
- **SC-014** (stage 3; FR-017): each check, guard, review and command that ran on the map project's work before stage 3 runs on it after.
- **SC-015** (stages 4 and 5; FR-032, FR-033, FR-034): the sample is added to a running container by a link and a task of it lands there, with no
  remake between. Asked by its path or by its folder, each command answers for the sample. After the remake the same path is a mount, its
  files as they were left.
- **SC-016** (stage 4; FR-035): in the guards' tests a commit and an edit in a work tree of a project `karo` is told to work on pass, by its path
  and by its folder. A commit, an edit or a new branch in `karo`'s main checkout is refused by either name. A commit in the GM's notes in
  `/host-l7r-repo/setting/`, in a folder of no such project, or through a link to either is refused, and so is each edit refused today.

## Choices

Neither the GM's words nor the approved proposal says these; each is the simpler route.

- The kinds of tie in FR-006 are the session's.
- An item has one side, by its main use, rather than a fourth side for mixed ones (FR-005).
- The check reads code alone, tests and comments included: programs, scripts and make files. Process decisions and documents are counted in
  stage 1, but a new tie in one is not refused, since the proposal says "code".
- Tests that need the map project's code or files are mended although examples in tests stay (FR-020): in `karo`'s repository they could not run.
- The check has no escape (FR-013); a wrong side or word is corrected instead.
- A free builder goes to whichever of the two projects has fewer at work, or to the other where that one has nothing ready. The GM's words leave
  open how the two share.
- The sample needs no repository on GitHub: one in its folder under `/host-l7r-repo` serves.
- The projects `karo` is told to work on (FR-035) are itself and the one FR-026's setting names, not every project the container holds.
- FR-035 adds no refusal: an edit there that only the root guide forbids today is not given a guard.
- How the history goes along is left to stage 5's plan. This repository's own history is not rewritten either way
  (`HISTORY_NEVER_REWRITTEN`).

## Review history

- 2026-12-28, round 1: CHANGES REQUIRED, 4 items (research tools in both build kinds; factory matter in map files; programming terms and
  wrong words; unplaced new code files alone), applied, with the name `karo`.
- 2026-12-28, round 2: FAITHFUL.
- 2026-12-28, after round 2: SC-007 added on the GM's words of that day; round 2's FAITHFUL does not cover it.
- 2026-12-28, after round 2: comments named in Choices beside tests, by the coordinating session's ruling.
- 2026-12-28, round 3: FAITHFUL on 6fab9802d5, SC-007 and the comments line covered.
- 2026-12-28, after round 3: each criterion given the ids of the requirements it tests, or `(spec-wide)`; no wording changed.
- 2026-12-28, after round 3: SC-008 and SC-009 added for FR-010, FR-014 and FR-015, which no criterion tested; no requirement added.
- 2026-12-28, round 4: FAITHFUL on f6f51d854a, SC-008, SC-009 and the ids on SC-001 to SC-007 covered.
- 2026-12-28, after round 4: stages 3 to 5 given their requirements (FR-016 to FR-031), SC-004 to SC-006 brought into line with one container for
  several projects, SC-010 to SC-014 added; an exception for records proposed.
- 2026-12-28, round 1 of that amendment: FAITHFUL on 565991cca0, 8 mended (records exception settled in three places; which build runs; history copied whole, twice;
  test examples' number; renaming figure's method).
- 2026-12-28, round 2 of that amendment: FAITHFUL on 362ad1396e, 5 mended (four task titles after T09's results; test examples' row in plan D13).
- 2026-12-28, after that amendment: a path for each project, a project added by a link and the guards' way through (FR-032 to FR-035, SC-015, SC-016)
  added on the GM's words of that night; the sample's folder in Choices.
- 2026-12-28, round 1 of the paths amendment: CHANGES REQUIRED, 6 items (main checkout refused by either name; remake no pause; which GM's notes;
  drive wanted sooner; T37 tests SC-015; T42 takes FR-026), applied.
- 2026-12-28, round 2 of the paths amendment: FAITHFUL on 0ff0ed45b4, 2 mended (`NO_LOCAL_BRANCHES` changed by T43 too; D16 names FR-035's rules).
- 2026-12-28, after that amendment: stage 3 made smaller on the GM's yes of 7:50 PM (FR-016, FR-019, FR-020, SC-004, SC-010), an exception for
  hand-written decisions and documents proposed, and setting `karo` up elsewhere put out of scope.
