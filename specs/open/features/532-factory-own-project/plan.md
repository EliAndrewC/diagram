# Implementation Plan: `karo`, the factory, sorted from the maps by a program, and new ties refused

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-28

## Summary

One new crate of the gate reads the committed lists - the sides, the hand placings and the words - and gives every file, process decision
and open task its side and its ties. `make split-count` prints the counts, and a step of `make builder-checks` asks the same code about the
lines a change adds. This plan covers stages 1 and 2 alone; stage 1's counts bring the amendment that plans stages 3 to 5.

## Rules Check

- **The historical grounding bookends**: N/A, nothing a generator asserts about the world changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, nothing on a map is placed, moved or removed.

## Decisions

### D1 One reader for the count and the check (T01, T03, T06; FR-006, FR-009, FR-011)

A crate under `rust/gate/crates/` holds the placing and the tie reading, and both `make split-count` and the check call it. Two readers would
come to disagree about what a tie is. Turned down: a one-off script for stage 1, since stage 3 reads its progress from the same count
(FR-007).

### D2 The lists are data, read from the tree judged (T01, T03, T04, T06; FR-004, FR-011, FR-013)

The folder `.settings/split/` holds the path patterns with their side, the hand placings, each with its reason, and the words. A wrong side
or word is corrected there, with its reason. All are read when the program runs, never compiled in, so an older build of the tool still
judges a tree by that tree's own lists. The folder is on the project settings' side, so the map words in it are not ties.

### D3 How a side is found (T01, T02, T04; FR-001 to FR-005)

A hand placing comes first; then:

- a file: the longest path pattern that fits it. The research tools' patterns say map project (FR-003).
- a process decision: its own mark, `"about": "maps"` in its `ident.json`, which puts it on the map project's side; one without it is the factory's
  (`MAP_DECISIONS_MARKED_APART`, whose mark was made for this move). The files that cite it, from its `refs.json`, only help to find a wrong mark.
- an open task: the side of most of the files it names, else its header's `kind`, whose second half says `tooling` or `map`. The files come
  first because a research tool's task is `tooling` by its kind and the map project's by its files.

An even split, or nothing to go by, is unplaced. Turned down: placing by how many map words a file holds. That measures ties, not use, and
would put the most entangled factory files on the wrong side. An unplaced item's word count is printed beside it as a help to whoever
places it.

### D4 What counts as a tie (T03, T06; FR-006, FR-010)

- Built on: a dependency in a `Cargo.toml` across the line, in either direction, one used for tests alone among them. The research tools'
  packages are on the map project's side, so a gate package that builds on one is a tie.
- A folder or file: a path, or part of one, that the sort puts on the map project's side.
- Any other name: a whole word or phrase of the word list, with names in code split at their underscores and capitals. Words that programs
  use in their own sense, `map` above all, are listed only in phrases that can mean nothing else, so `.map(` and `HashMap` never match.
- Factory rules or code in an item on the map project's side: the program lists as candidates those that name factory decisions, tools or
  folders, and a session marks in the hand placings which of them hold factory matter and which only use the factory. A program cannot tell
  the two apart: a guide that says to run `make map` is no tie, and the workflow rules in the root `CLAUDE.md` are one.

Comments and tests count, shown apart in the totals because they are cheaper to mend. The check judges added lines alone. A line that
only moved passes where it came from a file already on the factory's side, since its tie stood before the change (FR-010). One moved in from
any other file is a new tie, and is refused.

### D5 The check's tests use a made-up project (T06; FR-014)

The planted ties stand in a small made-up tree with its own lists, whose words are none of the map project's, so the check does not
refuse its own tests. Reading the lists from the tree judged (D2) makes this possible.

### D6 The check is a step of `make builder-checks` (T06; FR-009, FR-012)

That is what every builder runs before handing in; `make quick` they do not run, and the push's checks are switched off now, so in either
place nothing would enforce FR-009. It reads the change's added lines in code files alone; a `Cargo.toml` is a code file here, since a
dependency is a tie (D4). It has its row in `rust/gate/crates/checks/builder-steps.json`, which says a run should take under 0.1 processor
seconds (GUESS), and `builder-step-check` judges that row before the step goes in (`BUILDER_STEP_WEIGHED.row_judged`). It never turns a
promotion red, so no promotion waits on it.

A change that no builder hands in does not meet that step. A tie it adds is mended at a named point: the lane runner's four-hourly look
(`make pace`) runs the count and files one task, first in the queue, naming each tie of the first three kinds added since the last look and
the commit that added it. Such a tie is so caught within one look. SC-003 is read from the same looks.

## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 every tracked file given a side | FR-001 to FR-005, FR-007 | `make split-count` prints the files on each side and the unplaced; its total equals `git ls-files` | - |
| T02 every process decision and open task given a side | FR-001, FR-004, FR-005 | the same command prints both; the totals equal the decisions' directories and the open tasks | T01 |
| T03 the ties counted by kind | FR-006, FR-007 | the six kinds with their counts, the fifth as candidates, and each tie's file and line on request; `building_maps` shows as built on factory code, and `checks` as built on the research tools | T01 |
| T04 the unplaced placed and the fifth kind marked by hand, and the sort checked | FR-004 to FR-006, SC-001 | nothing unplaced and no candidate unmarked; 50 items drawn at random and read, with the number found wrong | T02, T03 |
| T05 stage 3 estimated | FR-008, SC-002 | the GM has the counts and, for each kind of tie, how it would be removed, in how many tasks and on what ground | T04 |
| T06 new ties refused | FR-009 to FR-014, SC-003 | a planted tie of each of the three kinds and an unplaced new code file refused; a clean factory change, one that uses `.map(`, a map change and an unplaced new document passed; a line naming maps refused when moved in from a map file, and passed when moved between factory files; a tie planted past the step named, with its commit, in one task filed first in the queue by the next `make pace` look; the step's row in `builder-steps.json` adopted by `builder-step-check` | T04 |

FR-015 needs no task: nothing in stages 1 and 2 pauses a builder.
