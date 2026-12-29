# Implementation Plan: `karo`, the factory, sorted from the maps by a program, and new ties refused

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-28

## Summary

One new crate of the gate reads the committed lists - the sides, the hand placings and the words - and gives every file, process decision
and open task its side and its ties. `make split-count` prints the counts, and a step of `make builder-checks` asks the same code about the
lines a change adds. That is stages 1 and 2, built on 2026-12-28.

Stages 3 to 5: a project keeps its names in its settings and hands over its own checks as programs to start, so that `karo` is built on nothing of
the maps'. Every lookup asks which project it is for, which lets one `karo` work on itself and one other project. A small Python project proves
it, and the move follows. T10 to T40 are the part that can be planned now; D13 says what waits for figures.

## Rules Check

- **The historical grounding bookends**: N/A, nothing a generator asserts about the world changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, nothing on a map is placed, moved or removed.

## Decisions

<!-- plan-archive: T01 to T06 moved to plan-done.md, 2026-12-28 (feature 375 FR-044) -->
### D7 A project's settings are a folder, a file for each kind (T10, T19 to T26, T30, T34; FR-016)

`.settings/project/` in the project's own tree: `names.toml` for its folders, names, words and limits, then a file for each kind of thing it hands
over. One reader gives them, from the tree the command works in and when it runs, as D2 has it for the lists. A file for each kind lets several
builders fill them at once. Turned down: one file, which T20 to T26 would all edit.

### D8 What a project hands over is started as a program, never built in (T19 to T26; FR-017)

`karo` starts each listed program with the event or the changed files on its input and reads its answer. One that cannot be started is said and
never taken as passed. The map project's own go to `rust/maps/`, a package for each task, whose place on the map project's side T19 sets once.
Turned down: code that `karo` is compiled with, since a Python project would then need Rust, and each project a `karo` of its own. The cost is one
more program started where a guard of the project's is asked; T20 measures it.

### D9 Which project is told by the tree, and two kinds of state are kept apart (T11, T30 to T33; FR-021 to FR-026)

- A command run in a tree is for the project whose repository that tree belongs to. Where there is no tree, as in the scheduler, the project comes
  from the list of projects in `karo`'s settings. A task id without a project means the tree's; across projects it is written with its project.
- What is one project's (branches, queue, promotion, logs) stays in its own git directory, as now. What is the container's (compile slots, token
  budget, the running build) stands outside every project, once.
- The running build is one that `karo`'s own promotion passed. One command moves it, forward or back, and nothing else does.
- A free builder goes to the project with fewer at work, or to the other where that one has nothing ready (a choice, in the spec's Choices).

Until the move, this repository is the project `karo`, maps included.

### D10 A file that holds both is split by what is general (T13 to T15, T17, T18; FR-018)

The general part moves to a factory package or page and its callers follow; the rest stays. The tasks leave the rows of
`.settings/split/by-hand.json` alone, since they would all edit that file; T29 takes them out.

### D11 Documents: programs mended, pages reworded, records left (T27, T28; FR-019)

A page that a program writes lists only what is on its own side. A page written by hand says "the project's" where it named the maps, or takes a
made-up example. Records are left as they are, by the exception the spec states
under stage 3.

### D12 Python is proved by a sample that a command can make again (T12, T34 to T36; FR-027, FR-028)

The sample's files stand in `tests/sample-project/`, and a command makes its repository in the container, with a bare one as its origin, so a
rebuilt container loses nothing. Before the move it runs beside this repository. How much takes Rust for granted nobody has counted: T12 does, and
says whether T34 is one task or more.

### D13 What is planned later, and by what figures (T09, T11, T12, T28, T29; FR-019 to FR-021)

An amendment files the rest of stage 3 once T09, T11, T12 and T28 have reported, and adds its tasks to what T29 waits for.

**Figures.** measured 2026-12-28 (`stage-3-estimate.md`; the ranges of tasks are GUESS, reckoned there from the size of past tasks)

| what is left | tasks | what settles it |
|---|---|---|
| working names and words in code, about 380 files | 15 to 25 | T09's files to a task, T11's list |
| made-up examples in tests, 947 files | 3 to 36, planned after T09 reports | T09 |
| hand-written decisions and documents, about 350 files after T28 | 13 to 24 | T28's files to a task |
| lookups that assume one project | no figure; the estimate leaves them out | T11 |

The first, second and fourth stand largely in the same files. They are cut by package, one pass a package, so none is gone through twice. That is
why the first waits, though it does not rest on the trial's answer about tests. The kind `paths` stood at 4,706 ties in the estimate and stands
at 3,845 since T08, 495 of them working (`make split-count`, 2026-12-28).

### D14 The move is tried whole on a copy, and takes the whole history (T37 to T40; FR-029 to FR-031)

`karo`'s repository gets a copy of this one's history as it is, and one commit there removes what is on the map project's side; here one commit
removes the factory's. No commit gets a new id, so every id that a record names still holds, and nothing is rewritten. The history is 46,474
commits and about 460 MB packed, measured 2026-12-28 (`git rev-list --count HEAD`, `git count-objects -vH`). Turned down: a history cut down to the
factory's files, which gives every commit a new id. The maps' history therefore stands in `karo`'s repository too, which the GM is told before T39, and can turn down.

The renaming is done by T37's program, on the copy first, then in the pause. The estimate's 4 to 12 tasks (GUESS) were for doing it by builders;
if T37 finds that much left by hand, the amendment after it files that. T38 writes how to go back at each step.

### D15 What is asked of Host (T39; FR-022)

No task changes the container. Before T39 the session asks Host, who does it on the GM's word, for a container started from `karo`'s repository
that holds that repository and the map project's, each at a path of its own, with the caches it mounts today. The request goes once T38 has the
paths. Nothing before the move needs it: the sample is made inside the container that stands.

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
| T11 the places that assume one project counted | FR-021, SC-010 | `make split-count` prints them, with file and line; their tasks estimated by package | - |
| T12 what is taken for granted of a language | FR-027 | each place listed, and the tasks a Python project needs | - |
| T13 `claims` split | FR-018 | the claims of process decisions in a factory package; the record's stay | - |
| T14 the map project's guides split | FR-018 | the root `CLAUDE.md` and six guides hold no factory rule | - |
| T15 its agents and decisions split | FR-018 | seven agents and three decisions hold none | - |
| T16 the page on the name | SC-007 | the three readings with their kanji, and which vowel is long | - |
| T17 the general parts of `record` and `pages` moved | FR-018 | no factory package uses either for them | T13 |
| T18 the general helpers moved | FR-018 | `units.rs`, `testkit.rs` and `glyph.rs` hold nothing general | T17 |
| T19 the list of what a project hands over | FR-017 | a listed program is started and its answer kept; one that cannot start is said | T10 |
| T20 the guards | FR-017, SC-014 | seven guards refuse as before, from `rust/maps/`; the time of a tool call before and after | T19 |
| T21 the checks | FR-017, SC-014 | six checks run as before, from `rust/maps/` | T18, T19 |
| T22 the measurements | FR-017, SC-014 | the same figures, from `rust/maps/` | T19 |
| T23 the reviews owed | FR-017, SC-014 | the same reviews are owed, asked of the list | T09, T18, T19 |
| T24 the arbiter and the bundles | FR-017, SC-014 | the same bundles, the maps' part from the list | T18, T19 |
| T25 what a landing asks | FR-017, SC-014 | the same changes refused, asked of the list | T18, T19 |
| T26 the lane and the tick | FR-017, SC-004, SC-014 | `make split-count TIES=dependencies` prints none outside tests | T25 |
| T27 the files that programs write | FR-019 | they name nothing of the map project's | T26 |
| T28 the first documents reworded | FR-019 | the hand-written pages in six folders of `docs/process/` name nothing of the map project's; files, ties and tokens recorded | T10 |
| T29 stage 3 closed by the count | SC-004, SC-010, SC-014 | no tie left but what the spec excepts; the excepted histories, audits, open tasks and open features shown apart by the program; no place that assumes one project | T09, T11, T12, T14, T15, T17 to T28, and D13's |
| T30 one scheduler, two queues | FR-022, FR-026, SC-011 | tasks of both projects at work at once; the other one changed by a setting | T11, T26 |
| T31 a promotion for each project | FR-023, SC-011 | a red in one, and the other lands | T30 |
| T32 the running build | FR-024, SC-012 | it changes by one command alone, and says which build it is | T31 |
| T33 a fault filed from another project | FR-025, SC-012 | a task in `karo`'s queue, with the project and the build | T32 |
| T34 build, test and lint from the settings | FR-027 | a project with no Rust and no Makefile is worked | T12, T26 |
| T35 the sample project | FR-028, SC-005 | one command makes it, and its tests pass | T34 |
| T36 the proof | SC-005, SC-011, SC-012 | the sample's task landed beside one of `karo`'s; the planted faults kept apart | T29, T33, T35 |
| T37 the renaming made ready | FR-030, FR-031 | a renamed scratch copy builds and its tests pass | T29 |
| T38 the move tried on a copy | FR-029, FR-031, SC-013 | two repositories on the machine, every item in one of them; the steps, their times, the way back | T36, T37 |
| T39 the move | FR-015, FR-029, FR-030, SC-009, SC-013 | both repositories pushed, builders started again; the session runs it | T38, and Host's part (D15) |
| T40 a map task on the running build | SC-006, SC-013 | it lands while a newer good build stands unused | T39 |

T09 to T16 wait for nothing and touch no file in common.
