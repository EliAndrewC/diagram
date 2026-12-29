# 532's spec: stages 1 and 2, built on 2026-12-28 (FR-001 to FR-014)

A part of [spec.md](../spec.md), moved out whole to keep it within the size bar. Its criteria are SC-001 to SC-003 and SC-008 there.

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
