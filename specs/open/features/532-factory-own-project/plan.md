# Implementation Plan: `karo`, the factory, sorted from the maps by a program, and new ties refused

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-28

## Summary

One new crate of the gate reads the committed lists - the sides, the hand placings and the words - and gives every file, process decision
and open task its side and its ties. `make split-count` prints the counts, and a step of `make builder-checks` asks the same code about the
lines a change adds. That is stages 1 and 2, built on 2026-12-28.

Stages 3 to 5, made smaller on 2026-12-28. The goal can do without the made-up examples in tests, the comments, and a rewording of the decisions and
documents written by hand, so none of these is a task. One script takes the names, paths and lookups out of the code that runs (T48), and one program does the
renaming (T38). In that part it is an overhaul, one change made many times over: its method is reviewed once, proven on one
package, then rolled out in batches with the compiler and the tests alone (D17).

A project keeps its names in its settings and hands over its own checks as programs to start, so that `karo` is built on nothing of the maps'. Every
lookup asks which project it is for, which lets one `karo` work on itself and one other project. The move comes first, on the GM's word, and a small
Python project proves it afterwards (D18).

## Rules Check

- **The historical grounding bookends**: N/A, nothing a generator asserts about the world changes.
- **The GM's setting**: N/A, no setting detail is written.
- **Placed right, never repaired**: N/A, nothing on a map is placed, moved or removed.

## Decisions

<!-- plan-archive: T01 to T06 moved to plan-done.md, 2026-12-28 (feature 375 FR-044) -->
<!-- plan's decisions split into plan/ (477 T384): the oldest decisions that stood here are in the parts listed below, in order - read one by `make plan-section T=D<n>`, amend it in its part -->
- `plan/decisions-01-d7-to-d15.md`
- `plan/decisions-02-d16-to-d17.md`
<!-- the decisions' parts end here: a decision below it was added since the last split -->

### D18 What comes before the move (T18 to T60; FR-015, FR-022 to FR-031)

The GM put the move before the Python proof on 2026-12-28 and wants it that night, so a task stands before T40 only where the move fails without it:

- `karo`'s repository would not build: T18 to T27 and T60.
- Its code would name the maps, or look in the wrong project: T12, T42, T48 to T53, counted by T30.
- The map project could not be worked from there: T33, and T53 for the green a hand-in is asked for.
- The pause would hold steps not tried: T38, T39, T44.

After it, in `karo`'s own repository: what programs write (T28), two projects at once (T31, T32), a fault filed from another project (T34), the guards'
way through (T43, needed only for a project that is still a link), Python, the sample and the proof (T35 to T37, T54 to T59), and a map task (T41).

A builder waits for another only where it needs that one's work: T38 starts now, on a copy of what stands, and is run again by T39; T30 counts beside T39. The longest
row is five tasks, such as T20, T27, T52, T39, T40. What the order costs: a tie or a Rust habit that only the sample would show is mended in `karo`
once it is public, and the maps then take the newer build.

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
| T11 the other crates' modules re-sorted by main use, filed by T09's builder | FR-005, FR-020 | the map project's modules on its side; the files with ties in tests and comments alone counted again | T09 |
| T12 the places that assume one project counted | FR-021, SC-010 | `make split-count` prints them, with file and line; their tasks estimated by package | - |
| T13 what is taken for granted of a language | FR-027 | each place listed, and the tasks a Python project needs | - |
| T14 `claims` split | FR-018 | the claims of process decisions in a factory package; the record's stay | - |
| T15 the map project's guides split | FR-018 | the root `CLAUDE.md` and six guides hold no factory rule | - |
| T16 its agents and decisions split | FR-018 | seven agents and three decisions hold none | - |
| T17 the page on the name | SC-007 | the three readings with their kanji, and which vowel is long | - |
| T18 the general parts of `record` and `pages` moved | FR-018 | no factory package uses either for them | T14 |
| T19 the general helpers moved | FR-018 | `units.rs`, `testkit.rs` and `glyph.rs` hold nothing general | T09 |
| T20 the list of what a project hands over | FR-017 | a listed program is started and its answer kept; one that cannot start is said | T10, T11, which edits the same list of sides |
| T21 the guards | FR-017, SC-014 | the map project's guards refuse as before, from `rust/maps/`; the time of a tool call before and after | T20 |
| T22 the crates `rustc` leaves out, by a setting | FR-017, SC-014 | no tie of `rustc` to the map project | T19, T20 |
| T64 a project's program built once and kept | FR-017 | `partial_citations` runs from `rust/maps/`, in a light tree too | T19, T20 |
| T66, T67 the other checks; `ci`'s switches | FR-017, SC-014 | the map project's checks run as before, from `rust/maps/` | T64 |
| T23 the measurements | FR-017, SC-014 | the same figures, from `rust/maps/` | T20 |
| T24 the reviews owed | FR-017, SC-014 | the same reviews are owed, asked of the list | T19, T20 |
| T25 the arbiter and the bundles | FR-017, SC-014 | the same bundles, the maps' part from the list | T19, T20 |
| T26 what a landing asks | FR-017, SC-014 | the same changes refused, asked of the list | T18 to T20 |
| T27 the lane | FR-017, FR-020, SC-004, SC-014 | `make split-count TIES=dependencies` prints none of its packages, tests included | T18 to T20 |
| T28 the files that programs write | FR-019 | they name nothing of the map project's | T40 |
| T30 stage 3 closed by the count | SC-004, SC-010, SC-014 | no tie left but what the spec excepts; what is excepted shown apart by the program; no place in code that runs that assumes one project | T12, T18 to T27, T42, T49 to T53, T60 |
| T31 one scheduler, two queues | FR-022, FR-026, SC-011 | tasks of both projects at work at once; the other one changed by a setting | T40, T42 |
| T32 a promotion for each project | FR-023, SC-011 | a red in one, and the other lands | T31 |
| T33 the running build | FR-024, SC-012 | a tree of another repository runs it by its own Makefile and hook settings; it changes by one command alone, and says which build it is | T42 |
| T34 a fault filed from another project | FR-025, SC-012 | a task in `karo`'s queue, with the project and the build | T33, T40 |
| T35 the settings' file for a build | FR-027 | `build.toml` and its reader, the one form of answer; code of a kind no setting knows refused, not passed | T10, T13, T40 |
| T36 the sample project | FR-028, FR-033, SC-005, SC-015 | one command makes it in its folder and links its path, and its tests pass; no remake | T35, T42, T43, T54 to T58 |
| T37 the proof | SC-005, SC-011, SC-012, SC-015 | the sample's task landed beside one of `karo`'s, before any remake since the sample was added; the planted faults kept apart | T31, T32, T34, T36 |
| T38 the renaming made ready | FR-030, FR-031 | a renamed scratch copy builds and its tests pass; the program is run again on the copy T39 makes | - |
| T39 the move tried on a copy | FR-029, FR-031, FR-036, SC-013, SC-017 | two repositories on the machine that both build, the map project's on the running build, every item in one of them, neither with the other side's settings; a hand-in with no green is refused in the map project's copy; the steps, their times, the way back; the price so far and the trouble met | T33, T38, T49 to T53 |
| T40 the move | FR-015, FR-029, FR-030, SC-009, SC-013 | both repositories pushed, builders started again; the session runs it | T30, T39, T44 |
| T41 a map task on the running build | SC-006, SC-013 | it lands while a newer good build stands unused | T40 |
| T42 the list of projects, and a path resolved | FR-026, FR-032 to FR-034, SC-015 | a project added by one command while the container runs; asked by its path or its folder, before a remake and after, the reader names the same project | T10 |
| T43 the guards' way through | FR-035, SC-016 | a commit and an edit pass in a work tree of the project worked; one in `karo`'s main checkout is refused by its path and by its folder, a new branch too; one in `/host-l7r-repo/setting/`, in another folder, or through a link to either is refused as today | T15, T40, T42 |
| T44 the new container tried | FR-022, FR-033, SC-015 | `/karo` and `/diagram` mounted, files as they were left; a task of `karo`'s built and landed there, builders not yet paused | T42, and Host's remake (D15) |
| T45 the page for readers from other projects | `request.md`, the 7:50 PM section | what holds elsewhere, by subject, and apart from it what is this laptop's or this project's own | - |
| T48 the overhaul's script and its first package | FR-016, FR-020, FR-021, FR-036, SC-017 | the script run over all packages in a copy, with counts; one package finished alone, its tests passing; the price, and whether a talk is due | T12, T42 |
| T49 the first batch | FR-016, FR-020, FR-021 | the guards' packages but those that T18, T27 and T60 change, which are T52's, hold no name of the map project's; its line in `overhaul.md` | T21, T33, T48 |
| T50 the second batch | the same | the same for the packages no task of D8 or D10 changes, the shell scripts, workflows and make files | T48 |
| T51 the third batch | the same | the same for the packages of T19 and T22 to T25 | T19, T22 to T25, T48 |
| T52 the last batch | the same | the same for the packages of T18, T26, T27 and T60 | T18, T26, T27, T48, T60 |
| T53 the lines left by hand | FR-016, FR-017, FR-020, FR-021, SC-004, SC-010, SC-014 | T48's list is empty; the factory's files build alone in a copy, their tests passing; a hand-in from a tree without the factory's scripts is asked for its green | T18 to T27, T33, T48, T60 |
| T54 a builder's checks and the hand-in | FR-027 | they run what the project lists, and a brief names it; T48's script deleted | T35 |
| T55 promotion and its repairs | FR-027 | a red test of the sample's is named, and charged to its change | T35 |
| T56 kinds of file | FR-027 | what is code, a test or a package comes from the settings | T35 |
| T57 commands without a Makefile | FR-027 | a builder's commands work in a tree that has none | T40 |
| T58 the checks that read Rust | FR-027 | they run where they are listed, and none fails where there is no Rust | T35 |
| T59 build folders | FR-027 | read from the settings | T35 |
| T60 filing, brief, plan and tick | FR-017, FR-020, SC-014 | they work as before, the maps' part from the list | T19, T20 |

T29 is withdrawn (D11). T46 and T47, filed twice, were withdrawn too. T12 is at work; T18, T19, T20, T38 and T42 are the next that can start.

### T21 repair r763 (check-4725: a shell write of `.settings/project/guards.toml` passed as no guard write)

**Small change.** T21 put `guards.toml` on the list of guard files (`guard_files::named`), and `make-only-hooks` keeps name lists of its own for the shell's writes, `GUARD_FILE` and `GUARD_NAMES`, which did not get it; T21's builder ran the changed crates' tests alone, so the test in `command_rules` that holds the lists together ran first at the correctness tier. Both lists now name the file, and so does `files_held` in `docs/process/GUARD_EDIT_STATES_REASON/CLAUDE.md`. Every other file that `named` holds passes the same test, so no other site lacks a name; the test now also asks a write by the bare name after a `cd`, the one form that shows a name missing from `GUARD_NAMES`. The lists stay apart: the patterns are searched in a command's text, where a path may be in pieces, and `named` judges one whole path. Mended beside it: `make project-add` (T42) handed `NAME`, a free-text variable, to the shell through make, which kept section 6 of `tests/hooks/test-make-only-hooks.sh` red; its recipe now names the shell's own variable.

**Aims.** (1) No complaint: a red test, `a_write_the_walk_cannot_place_is_a_guard_write_for_every_guard_file`, in check-4725 and on develop alone. (2) It counts nothing; it is one file missing from two lists. (3) The missing name is the cause and is added; the test over every held file keeps the next one from being left out.

### T21 Approach (checklist part A)

The small change above; nothing is left.
