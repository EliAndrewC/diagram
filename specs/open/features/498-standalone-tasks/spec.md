# Feature 498: standalone tasks - every task one file, specs/ split into open and closed, and everything in it referred to by number

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-19

**Status**: Open

**Affects**: tooling

**Approved**: the GM, 2026-12-19, "yes, I do want you to file that feature"

**Input**: `request.md` as it stood at c0414ff3a1, every section of 2026-12-19, and the two sections added since, as of
3c336e469e; for FR-014, also the section of 2026-12-25, as of 04d38ea441. Each requirement says which of these it rests on:

- **His words**: the quoted passages, all of 2026-12-19 but the one FR-014 dates 2026-12-25.
- **The proposal**: the section "The session's proposal he answered", and the session's summary in the first section. The session's
  words, not his; he had them before him when he approved the feature.
- **The session's dispatch** of 2026-12-19: what is done before what; and, sent with those two, a feature's task as a file.
- **A choice**: this spec's own, where none of the three speaks; the simpler route is taken.

## Why

General improvements are filed today in features that have no end of their own: the lane follow-ups and the task procedures ("the
general features" below), each with a spec, a task cap and successors. The GM wants them in a backlog where "each task is just an individual file", so that "there's
no overhead and it doesn't matter how large the backlog gets" (his words, put as a question about the proposal's shape, and then
built on). He named such a task: "Let's go with `standalone task` because `ticket` feels like it could refer to either a feature or a
task."

He saw that a path breaks when a file moves from open to closed, and that "in general, we probably shouldn't be doing that". The
proposal in `request.md` counts what the move touches.

## Scope

In: the task's file, a standalone one's and a feature's (US1); finding a feature or a task by number, and a check against new path
references (US2); the one move to the new layout (US3); closing as a move (US4); filings straight onto `develop` (US5);
fast-changing status kept out of git (FR-013).

Out:

- Taking `specs/` out of the process decisions' reference files: 495 T45's, done before any task here is worked.
- Settling the types of work: 495 T43's, the GM's review.
- Features themselves: a feature keeps its number, directory name, spec, plan, reviews and task cap, and its tasks their ids.
- Subfolders in `closed/standalone-tasks/`: the proposal allowed for them later, and the GM is "not that worried about the closed
  standalone tasks folder". It stays flat.

## User Scenarios & Testing

### User Story 1 - A task is one file (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a general improvement, **When** it is filed, **Then** one new file stands in `specs/open/standalone-tasks/`, named by its
   id alone (`S123.md`), with no spec and no feature made for it.
2. **Given** such a file, **When** its title changes, **Then** only its header changes: the file name and every reference stay.
3. **Given** a header with a field no tool knows, **When** any tool reads the file, **Then** the field is ignored; the filing tool
   alone warns where it looks like a known field misspelled.
4. **Given** a malformed file, **When** tasks are listed, **Then** it is in the list, with its file and what is wrong.
5. **Given** a standalone task, **When** it is ranked, held, briefed, reviewed, handed in, ticked or withdrawn, **Then** the tool that
   does so for a feature's task does so for it, given its id.
6. **Given** a task, standalone or a feature's, **When** a builder takes it, it is held or released, or its place in the order
   changes, **Then** nothing is committed and no tracked file changes (FR-013).

### User Story 2 - Found by number, wherever it stands (Priority: P1)

**Acceptance Scenarios**:

1. **Given** a feature's number, a feature's task (`F494.T12`, or `494 T12`) or a standalone task's id (`S123`), **When** a tool is
   given it, **Then** it finds the files whether they are open or closed, in the old layout or the new.
2. **Given** a path written before the move, in an old record or a command, **When** a tool is given it, **Then** it reads the number
   in it and finds the file where it is now.
3. **Given** a change that adds a reference by path to a feature or a task, **When** the check runs, **Then** it refuses the line
   and gives the same reference by number.

### User Story 3 - Everything moves once (Priority: P2)

**Acceptance Scenarios**:

1. **Given** FR-011's order met, **When** the script is run, **Then** each feature stands under `specs/open/features/` or
   `specs/closed/features/` by its state, and the general features' open tasks are standalone tasks, but those FR-010 leaves
   until they finish.
2. **Given** a task that moved, **When** it is asked for by its old reference, **Then** the tools act on the standalone task.
3. **Given** a builder's tree cut before the move, **When** its work lands after it, **Then** it lands by the usual route, with nothing
   lost, and no file is left in the old layout (FR-010).

### User Story 4 - Closing moves the file (Priority: P2)

**Acceptance Scenarios**:

1. **Given** a task ticked or withdrawn, or a feature that closes, **When** the tool records it, **Then** the same change moves it
   from `open/` to `closed/`, a feature's task to its feature's `tasks/closed/`, and no reference to it is edited.
2. **Given** a closed feature or task reopened, **When** it is recorded, **Then** it moves back the same way.

### User Story 5 - A filing is on develop at once (Priority: P1)

**Acceptance Scenarios**:

1. **Given** two filings side by side, each of any of FR-014's three kinds, **When** both are filed, **Then** both are on `develop`
   at once, under two ids, with no merge conflict.

### Edge Cases

- Two features share the number 196: given the number alone, a tool names both and acts on neither; the directory name tells them
  apart. Neither is renumbered (a choice).
- A feature done but for the GM's review is open, as it is today.
- A general feature whose open tasks have all moved closes by its usual route; a moved task holds it no more (a choice).
- A feature its Status closes takes no task, as today (489 FR-010). A task filed on one closed by its ticks alone reopens it, which
  moves files, so it goes through `staging` (FR-014).
- `specs/task-map.tsv`, which belongs to no feature, stays where it is (a choice).
- A file in the wrong folder for its state: the lookup still finds it, and the check names it (a choice).

## Requirements

- **FR-001**: A task is one file, "both for feature tasks and standalone tasks" (his words), its name "only the ID", which never
  changes (his words of a standalone task; of a feature's, a choice). The header's id is the same, without the name's `.md` (a choice).
  - A standalone task's id is `S` and a number, `S123`, apart from feature 123 and a feature's T123 (the proposal).
  - A feature's is `F498.T06` (the dispatch), its numbers as they stand today. Its file is in the feature's `tasks/`: "each feature
    should get a tasks/ subdirectory" (his words); finished, in `tasks/closed/` (a choice, FR-012).
  - No id is given twice, to a task or a feature, however many are filed at once (the dispatch; how, the plan's D2).
- **FR-002**: The file opens with a machine-readable header, ended by "a line that just contains `---`" (his words): a first line
  `---`, then `key: value` lines, then that line, then the rest of the task (the proposal). The known fields are id, title, type,
  waits-on and touches (the proposal); id and title are required (a choice). Type may be absent until the types are settled, 495 T43
  (a choice, from the dispatch); at the move, the tasks already filed as files are labeled too, and from then on type is required (a
  choice). A field that names a task or a feature says which: `S118` a standalone task, `F123.T118` a feature's task (his words:
  "something like" these, "to disambiguate"), `F123` a feature (the session's reading, in `request.md`).
- **FR-003**: A tool ignores a field it does not know (his words: "any tool that doesn't consider those things just ignores them"); the
  filing tool warns of a likely misspelling (the proposal).
- **FR-004**: A malformed file is reported and never dropped from a list (the proposal). Malformed is: no opening `---`, no ending
  `---` within a maximum number of lines ("up to some max amount", his words; the number is the plan's, a GUESS), a header line that
  is not `key: value`, a required field missing, an id that is not the file's name (a choice), or, in a field that names a task or a
  feature, `id` among them, a value that is not in one of FR-002's forms, such as a bare number or a lone `T118` (the bare number,
  the session's reading in `request.md`; the rest, on his "to disambiguate").
- **FR-005**: A standalone task has no spec and no task cap (the proposal). What a feature's task has today in its line, plan
  section and queue entry stands in the task's one file, of either kind, FR-013's status aside, and the same tools work both (a
  choice, from his "each task is only a single file" and, of a feature's, "should also have their own files"). Filing a feature's
  task adds that file and changes no other tracked file (the dispatch). Once the format, the lookup and FR-007's check stand, new
  general work is filed this way (the proposal); a feature's new tasks are as soon as the tools work them (a choice).
- **FR-006**: Features and tasks are referred to by number, never by path (the proposal, on his "we probably shouldn't be doing that"),
  and a file inside a feature by the feature's number and the file's name in it (a choice). Every tool finds them through one lookup
  that reads both layouts and takes an old path by its number (the lookup, the proposal; one, and the old path, choices). It reads
  FR-002's forms, and outside a header goes on reading the form "495 T45" (the session's reading).
- **FR-007**: A check refuses a new reference by path, in either form FR-009 names (the proposal; the forms, a choice). Exceptions, for
  `spec-fidelity` to rule on: what FR-009 leaves as written, and the lookup's own code and its tests. A line added under `specs/`
  after the check stands is judged like any other; a file that only moves adds no line (choices).
- **FR-008**: `specs/` is laid out as he drew it: `open/` and `closed/`, each with `features/` and `standalone-tasks/`. A script
  moves everything there once, at a quiet moment (the proposal): each feature by its state, its directory name kept with its words
  (a choice: he is "ambivalent"), and the open tasks of the general features, the follow-up and procedure ones, which become
  standalone tasks, labeled with their type. A real feature's open tasks stay in it, each turned into its file (the dispatch) and
  labeled too; tasks closed before the move stay as written in the feature's archive, where the lookup finds them (choices). The
  plan lists which features are which. A moved or turned task keeps its plan section, review record, place in the order, holds and
  waits, and its old reference goes on working (a choice, as 489's move did); its waits are written in FR-002's forms. The script
  turns the references by path in its line and plan section into numbers, the GM's quoted words aside. `closed/standalone-tasks/`
  is flat (Scope).
- **FR-009**: With the move, references by path in living documents and code become numbers, the process decisions' own references
  to features among them (the proposal; the last, 495 T45's line). An open feature's spec, plan and tasks, with their parts, are
  living documents. Two forms are covered: the numbered one, `specs/open/features/NNN-<name>`, and the pattern, as in `specs/open/features/<feature>/spec.md` or
  `specs/open/features/*/request.md`, or as a regular expression in code, `specs/.{4,6}/features/(\d{3})-`, which is rewritten to the lookup or to the new layout.
  Left as written, exceptions for `spec-fidelity` to rule on: historical records (the proposal) - `docs/records/`, each decision's
  `history.md` and `measurements/`, captured output and fixtures, closed features' text, and in open features the archives, closed
  tasks, review records and Review history; and the GM's words, in every `request.md`, source block and quotation.
- **FR-010**: The move neither stops nor breaks a builder's tree in flight (choices, all).
  - A task that a builder's tree or a waiting hand-in holds when the script runs stays in its feature under its old id, as a file
    like the rest, and is finished there. Let go unfinished - its tree dropped, its hand-in withdrawn - a general feature's becomes
    a standalone task then, by the same tool.
  - A tree cut before the move works on in the old layout. When its work lands, the landing puts what it changed or added in the new
    layout, a task's line, plan section and tick in its file, and turns the references by path in the lines it changed into numbers,
    FR-009's exceptions aside, with no hand edit.
  - The lookup reads the old layout until the move is in every working tree, with the task branch it stands on, and in every hand-in
    still waiting to land; then that reading is removed (SC-006 gives the commands). Parked and ended refs do not count: work taken
    up from one later first goes through the same conversion. An old path written in a text is still taken by its number (FR-006).
- **FR-011**: The order. No task of this feature is worked before 495 T45 is done (his words: "before we work that feature, we should
  fix our reference assembly code"). Then the format, the lookup and the check; then the move, after the GM has reviewed the types of
  work, 495 T43 (the dispatch for the labels; that the whole move waits, so that each task moves once and labeled, is a choice resting
  on the proposal's "nothing reorganized until the types of work are settled").
- **FR-012**: Closing a standalone task or a feature moves it to `closed/` in the change that records it, with no step for anyone to
  remember (the proposal); reopening moves it back (a choice). A feature's task moves so from its feature's `tasks/` to
  `tasks/closed/` (the dispatch; the folder, a choice).
- **FR-013**: What a task is stays in git. What changes fast - "who's working on it, what's on hold, and the queue order" - is kept
  "outside of Git" (his words), for a feature's tasks as for standalone ones. A task's waits on another task are part of what it is,
  so they stay in its header (the dispatch).
- **FR-014**: A new feature, a new standalone task and a new task on an existing feature "which doesn't update the rest of the
  feature" go "directly onto the develop branch" (his words), waiting for no promotion. Such a filing only adds files, each a new
  task's or in a new feature's directory (a choice, on his "entirely about new files"); its checks run as today (a choice).
  - **Edits**: any other filing of files under `specs/` alone - an edit of a feature's spec, plan, `request.md` or standing task - goes
    onto `develop` at once too, where it merges cleanly with `develop`'s copies (S1524, taken here as a choice).
  - **What still goes through `staging`**, whole (S1524): a filing that changes a file outside `specs/`, the process decisions'
    generated `refs.json` aside; one that moves or deletes a file; one that conflicts; one that finishes or ticks a task; one that edits
    a file `develop` lacks, or a `tasks.md` that `develop` holds with other text; and one that meets another ground of
    `FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break`. At the promotion its files under `specs/` set off no compiling and no test.
  - **Why edits no longer wait**: this requirement sent them through `staging` on his "probably does need to go through staging" of
    2026-12-19, and on the dispatch. On 2026-12-25 he asked of a promotion then running: "Does that mean that when we file new tasks,
    that that kicks off the compiler to run tests as part of the promotion? Surely that shouldn't be a thing that we do." The later and
    surer words are followed. They name new tasks, not edits; but the promotion running then, by its start time, held nine edited task
    files and nothing else (S1524's record), so S1524 read them as reaching edits. The harm he had named on 2026-12-19, "merge
    conflicts", is still kept off `develop`, since a filing that conflicts waits.
  - 497 T45, the stopgap on today's shared files, is removed when this stands (the dispatch).

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-005): a standalone task is filed, briefed, handed in and ticked by its id, with one file made and
  no spec; a feature's task likewise, no other tracked file changed by its filing; two filings of one kind, new features among them,
  run at once from two trees give two ids.
- **SC-002** (FR-003, FR-004): tests hold that an unknown field changes no tool's answer, that a misspelled one is warned of at
  filing, and that each kind of malformed file, a bare number in `id` and in `waits-on` and a lone `T118` in `waits-on` among them,
  is listed with its fault.
- **SC-003** (FR-006): the same commands, given the same numbers, find the same features and tasks before the move, after it and
  after a close; `git grep -nE '"([^"]*/)?specs[/"]' -- rust scripts Makefile` and SC-004's third search find no tool that looks in
  `specs/` but through the lookup, the rest being the lookup itself, tests, `task-map.tsv` and the sparse-checkout pattern SC-004
  names.
- **SC-004** (FR-007, FR-008, FR-009): after the move these three searches find only FR-007's and FR-009's exceptions
  and the sparse-checkout pattern in `scripts/take-tip.sh`, which names no feature; a test line adding either form, each spelling of
  the pattern form among them, is refused:
  - numbered: `git grep -nE 'specs/((open|closed)/(features|standalone-tasks)/)?([0-9]{3}-|S[0-9]+)'`
  - pattern: `git grep -nE 'specs/(<[^>]*>|\*|NNN|\[[^]]*\]|\$\{?[A-Za-z_(]|\{[^}]*\})'`
  - pattern as a regular expression: `git grep -nE 'specs/\)?\(?(\(|\\[a-z])' -- rust scripts Makefile .claude`
- **SC-005** (FR-002, FR-008, FR-010): the features and the open tasks counted before the move are all there after it, each once;
  the general features hold no open task but those FR-010 leaves, and none once those finish or are let go; every old reference to a
  moved task reaches it; every open task has a type and none is a line of a `tasks.md` or its parts; nothing but the two folders and
  `task-map.tsv` stands in `specs/`, and neither `standalone-tasks/` folder holds a subfolder.
- **SC-006** (FR-010): a test lands a tree cut before the move that edited a task list, filled a plan section, ticked a task and added
  a file to a feature: all arrive in the new layout. Every tree in flight at the real move lands or is withdrawn with nothing lost.
  The old layout's reading is removed only once, with `<move>` the move's commit, this prints nothing:
  `git worktree list --porcelain | sed -n 's/^HEAD //p' | while read h; do git merge-base --is-ancestor <move> $h || echo $h; done`
  and the same `merge-base` test passes for each hand-in `make lane` shows waiting or in a batch.
- **SC-007** (FR-011): 495 T45's tick comes before any task of this feature is started, and 495 T43's before the move.
- **SC-008** (FR-012): after a close and after a reopen, a feature's task among them, the file stands in the folder of its state,
  and the change edited no reference.
- **SC-009** (FR-013): a builder's claim of a task, a hold, a release and a change of order each write no commit and change no file
  git tracks, tested on a feature's task and on a standalone one.
- **SC-010** (FR-014): a test files each pair of the three kinds side by side from one `develop` commit, two tasks of one feature
  among them: both reach `develop` with no promotion, each adding files alone, and neither they nor the next promotion meet a
  conflict. A changed spec, plan and existing task, each merging cleanly, reach `develop` as they are filed; a filing that FR-014
  still sends through `staging` waits there whole. Nothing of 497 T45 is left.

## Review history

- 2026-12-19, round 1: CHANGES REQUIRED, 6 items (live specs' paths rewritten; moved tasks' paths; held tasks let go; old layout's
  end; header gaps; searches and pattern form), applied, with the GM's later words on fast-changing status (FR-013, SC-009).
- 2026-12-19, round 2: CHANGES REQUIRED, 3 items (status changes no tracked file; regular-expression spelling searched; landing keeps
  FR-009's exceptions), applied, with the GM's later words on ids (FR-001, FR-002, FR-004, FR-006).
- 2026-12-19, round 3: CHANGES REQUIRED, 3 items (ambiguous ids reported as malformed; SC-003 allows `take-tip.sh`; T14's end
  condition), the first two applied here, the third in `tasks.md` by the spec-cycle.
- 2026-12-19, round 4: CHANGES REQUIRED, 1 item (T15 named `specs/CLAUDE.md`, against SC-005), applied in `tasks.md` by the
  spec-cycle; no change to the spec.
- 2026-12-19, round 5: FAITHFUL.
- 2026-12-19, a feature's task as a file, round 1: CHANGES REQUIRED, 2 items (closed feature takes no task; ids, not numbers),
  applied, with the GM's words on `tasks/`.
- 2026-12-19, a feature's task as a file, round 2: FAITHFUL.
