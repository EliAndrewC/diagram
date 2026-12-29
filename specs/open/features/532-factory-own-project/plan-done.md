# 532-factory-own-project - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-28 -->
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

<!-- plan-archive: archived 2026-12-28 -->
### D1 One reader for the count and the check (T01, T03, T06; FR-006, FR-009, FR-011)

A crate under `rust/gate/crates/` holds the placing and the tie reading, and both `make split-count` and the check call it. Two readers would
come to disagree about what a tie is. Turned down: a one-off script for stage 1, since stage 3 reads its progress from the same count
(FR-007).

### D2 The lists are data, read from the tree judged (T01, T03, T04, T06; FR-004, FR-011, FR-013)

The folder `.settings/split/` holds the path patterns with their side, the hand placings, each with its reason, and the words. A wrong side
or word is corrected there, with its reason. All are read when the program runs, never compiled in, so an older build of the tool still
judges a tree by that tree's own lists. The folder is on the project settings' side, so the map words in it are not ties.

<!-- plan-archive: T01 to T04 moved to plan-done.md, 2026-12-28 (feature 375 FR-044) -->
<!-- plan-archive: archived 2026-12-28 -->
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

<!-- plan-archive: archived 2026-12-28 -->
### D5 The check's tests use a made-up project (T06; FR-014)

The planted ties stand in a small made-up tree with its own lists, whose words are none of the map project's, so the check does not
refuse its own tests. Reading the lists from the tree judged (D2) makes this possible.

<!-- plan-archive: archived 2026-12-28 -->
### D6 The check is a step of `make builder-checks` (T06; FR-009, FR-012)

That is what every builder runs before handing in; `make quick` they do not run, and the push's checks are switched off now, so in either
place nothing would enforce FR-009. It reads the change's added lines in code files alone; a `Cargo.toml` is a code file here, since a
dependency is a tie (D4). It has its row in `rust/gate/crates/checks/builder-steps.json`, which says a run should take under 0.1 processor
seconds (GUESS), and `builder-step-check` judges that row before the step goes in (`BUILDER_STEP_WEIGHED.row_judged`). It never turns a
promotion red, so no promotion waits on it.

A change that no builder hands in does not meet that step. A tie it adds is mended at a named point: the lane runner's four-hourly look
(`make pace`) runs the count and files one task, first in the queue, naming each tie of the first three kinds added since the last look and
the commit that added it. Such a tie is so caught within one look. SC-003 is read from the same looks.

<!-- plan-archive: archived 2026-12-29 -->
### D10 A file that holds both is split by what is general (T14 to T16, T18, T19; FR-018)

The general part moves to a factory package or page and its callers follow; the rest stays. The tasks leave the rows of
`.settings/split/by-hand.json` alone, since they would all edit that file; T30 takes them out.

<!-- plan-archive: archived 2026-12-29 -->
### T21 repair r763 (check-4725: a shell write of `.settings/project/guards.toml` passed as no guard write)

**Small change.** T21 put `guards.toml` on the list of guard files (`guard_files::named`), and `make-only-hooks` keeps name lists of its own for the shell's writes, `GUARD_FILE` and `GUARD_NAMES`, which did not get it; T21's builder ran the changed crates' tests alone, so the test in `command_rules` that holds the lists together ran first at the correctness tier. Both lists now name the file, and so does `files_held` in `docs/process/GUARD_EDIT_STATES_REASON/CLAUDE.md`. Every other file that `named` holds passes the same test, so no other site lacks a name; the test now also asks a write by the bare name after a `cd`, the one form that shows a name missing from `GUARD_NAMES`. The lists stay apart: the patterns are searched in a command's text, where a path may be in pieces, and `named` judges one whole path. Mended beside it: `make project-add` (T42) handed `NAME`, a free-text variable, to the shell through make, which kept section 6 of `tests/hooks/test-make-only-hooks.sh` red; its recipe now names the shell's own variable.

**Aims.** (1) No complaint: a red test, `a_write_the_walk_cannot_place_is_a_guard_write_for_every_guard_file`, in check-4725 and on develop alone. (2) It counts nothing; it is one file missing from two lists. (3) The missing name is the cause and is added; the test over every held file keeps the next one from being left out.

### T21 Approach (checklist part A)

The small change above; nothing is left.
<!-- plan-archive: archived 2026-12-29 -->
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

Changed on 2026-12-29 (Q15): T30 and T48 to T53 come after the move.

<!-- plan-archive: archived 2026-12-29 -->
### D15 What is asked of Host (T44; FR-022, FR-033)

No task changes the container. The session asks Host for one remake, done once with the GM's word, tonight if it can be, for the external drive and the project mounts
together. In the container made anew each project on T42's list is mounted at its own path, `/karo` and `/diagram` among them, with
`/host-l7r-repo` and the caches it mounts today. `/karo` is an empty folder until T40. How the drive is used is planned with Host, not here.
If the drive is wanted sooner, the container is remade for it then, and once more for the project mounts; the links are made again after the first.

T44 tries the new container as soon as Host has made it, with a task of `karo`'s, and T40 waits for that. It does not wait for the rest. The remake ends what runs in
the old container, so the session and Host pick the time; the trees are on the laptop and outlive it. That stop is the remake's, not the pause of FR-015.
The sample is added later by D16's link; its mount comes with the next remake after that, which the session looks at then (SC-015).

<!-- plan-archive: archived 2026-12-29 -->
### T71 repair r764 (check-4773: two tests of crates T71 did not change read a rule it moved to the project)

**Small change.** T71 has the tick ask the project's list for the boxes under a task (`boxes`) and for what a closing feature owes (`close-owed`); a project that lists neither has nothing refused. Two tests make a project of their own that lists neither, and still expected the old answers: a tick refused for an open box (`land_hand_in`, `already_built/moot.rs`) and a claims round filed at a close (`lane_flow`, `flow/tests/shelved.rs`). T71's builder ran the tests of the crates it changed alone, so these ran first at the correctness tier. Each test's project now lists a program. The first answers a refusal; the second answers what the real check, `impl_check::missing_each`, finds missing in the test's own commit, so the words the filing reads stay the real ones. No code that runs is changed. The tier ran every crate built on the changed ones and these two alone were red, so no other test shares the cause.

**Aims.** (1) No complaint: two red tests in check-4773. (2) It counts nothing; two test projects lacked a list. (3) The missing lists are the cause and are added; the rule itself stands, as `.settings/project/tasks.toml` lists both programs.

### T71 Approach (checklist part A)

The small change above. Found and left: for the minutes between the refresh of develop's gate and that of the kept `l7r-maps-tasks`, a verb the old build does not know reads as a refusal. Filed as a task of this feature.
<!-- plan-archive: archived 2026-12-29 -->
### D8 What a project hands over is started as a program, never built in (T20 to T27, T60; FR-017)

`karo` starts each listed program with the event or the changed files on its input and reads its answer. One that cannot be started is said and
never taken as passed. The map project's own go to `rust/maps/`, a package for each task, whose place on the map project's side T20 sets once.
Turned down: code that `karo` is compiled with, since a Python project would then need Rust, and each project a `karo` of its own. The cost is one
more program started where a guard of the project's is asked; T21 measures it.

Each task frees packages of its own, tests included, so T21 to T27 and T60 go side by side once T19 and T20 are done:

| task | packages under `rust/` |
|---|---|
| T21 | `guard/src`, `guard/tree_rules`, `guard/run_state`; `check_rounds`, `set_down`, `records` and `os` of `guard/shared` |
| T22 | `checks`, `ci`, `rustc` |
| T23 | `measure`, `measure_session`, `trials`, `programs/measure` |
| T24 | `review_worlds`, `review_ledger`, `programs/reviews` |
| T25 | `arbiter`, `bundle`, `owed` |
| T26 | `cohort` and the `land_` packages |
| T27 | the `lane_` packages, `process_checks`, `programs/common` and `programs/rest`; `lane` and `queue` of `guard/shared` |
| T60 | `task` and the `task_` packages, `plan`; `lane_facts` and `tree_walk` of `guard/shared` |

A map module that two of these call is taken out by the later one to land. A package that is the maps' whole, such as `claims`, stays in its folder: its side is
told by the list, not by where it stands.

