# Feature 532: the software factory becomes a project of its own, `karo`, and the maps stay here

**Created**: 2026-12-28

**Status**: Draft

**Affects**: tooling

**Approved**: the GM, 2026-12-28, "yes please"

**Approved**: the GM, 2026-12-28, "I'd like to pull the software factory stuff we're working on now out into its own separate project and keep the map stuff here"

**Input**: `request.md`, "2026-12-28, 9:42 AM ET: the split proposed", approved in the section after it; its name in the last section

## Why

The GM, 2026-12-28: "I'd like to pull the software factory stuff we're working on now out into its own separate project and keep the map
stuff here", and "Something I'd like to prioitize this week, ideally starting today". The session answered with five stages, and the GM
approved them. The factory is the tooling that files, builds, checks, reviews and lands work. As a project its name is `karo`
(the GM, 2026-12-28: "I like `karo` a lot so let's go with that"); its side of the sort is still called "factory", as in the proposal.

## Scope

In: the five stages below. Tasks are planned for stages 1 and 2 alone. Stages 3 to 5 stand as success criteria until stage 1's counts are
in; this spec and its plan are then amended with their requirements and tasks.

Out:

- The research tools: they stay with the maps, since they serve the research record.
- An estimate of stage 3 before stage 1 is done.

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

## Builders during the split

- **FR-015**: Builders work on through stages 1 to 4 and are paused for the move alone.

## Success Criteria

- **SC-001** (stage 1; FR-001, FR-002, FR-003, FR-004, FR-005): the list's totals equal the files git tracks, the process decisions and the open tasks, counted separately; none is
  unplaced or placed twice. Of 50 items drawn at random and read by hand, at most 2 are on the wrong side (both figures GUESS).
- **SC-002** (stage 1; FR-006, FR-008): the GM has the counts by kind and the estimate of stage 3.
- **SC-003** (stage 2; FR-007, FR-009, FR-011, FR-012, FR-013): from the day the check lands, a second run of the count shows no tie of the first three kinds that a later change
  added.
- **SC-004** (stage 3, the ties removed; FR-002, FR-006, FR-007): names and folders stand in each project's settings, and the program counts no tie of the first
  five kinds.
- **SC-005** (stage 4, proved; FR-002): on a small sample project that has nothing to do with maps, `karo` takes a task from filing to landing,
  with only that project's settings written for it and no change to `karo`'s code.
- **SC-006** (spec-wide) (stage 5, moved): `karo` is in a repository of its own with its history. The map project uses a fixed version of it, and
  moves to a newer one only when we choose. A map task is built and landed on that version.
- **SC-007** (spec-wide) (stage 5, the name explained): the new project's page on its name holds all three readings of `karo` with their kanji: 家老
  (*karō*), a chief retainer; 火炉 (*karo*), a furnace; 過労 (*karō*), overwork. It says which vowel is long: the *o* of the first and third,
  not of the second. The GM, 2026-12-28: "we should add this subtlety and the third meaning to our notes and whatnot which explain the
  project name".
- **SC-008** (stage 2; FR-010, FR-014): the check's tests show each case FR-014 names, and a change to a file that holds a standing tie
  passes.
- **SC-009** (FR-015): no builder is paused for this feature before stage 5's move.

## Choices

Neither the GM's words nor the approved proposal says these; each is the simpler route.

- The kinds of tie in FR-006 are the session's.
- An item has one side, by its main use, rather than a fourth side for mixed ones (FR-005).
- The check reads code alone, tests and comments included: programs, scripts and make files. Process decisions and documents are counted in
  stage 1 and mended in stage 3, but a new tie in one is not refused, since the proposal says "code".
- The check has no escape (FR-013); a wrong side or word is corrected instead.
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
