# The types of work

The GM signed this page off on 2026-12-22 (495 T43; written by 495 T37, 2026-12-19; the shapes added after his first round and moved
to [shapes.md](shapes.md) after his second, 500 T54, 2026-12-22). No tool reads this file; the move of 2026-12-25
(498 T12) and what reads or files a task after it (498 T37) have its types and signs copied in `work_type.rs`. Research was given a
narrower meaning by the GM on 2026-12-25 (S1578), and Rule text took what it lost. The signs were set again the same day against the
types that 938 open tasks were given by reading (S1586), and what a line most often names only in passing was taken out. Token-efficiency
was added that evening on the GM's word (S1816), and Speed-up gave the tokens up to it. They stay
rough: 367 of the 938 lines show exactly the types that reading gave (268 before).

A **type** says what a piece of work is about, so that the questions worth asking about such work can be kept in one place. There
are twelve, in two groups. The first eight say what the work touches; the last four say what it does. A task can be of several
types, and then each type's questions apply to it: making a hook faster is both Hook and Speed-up, and
making its message shorter is both Hook and Token-efficiency.

| Type | The work is on | Tasks whose line shows it, of 1,948 |
|---|---|---|
| **Hook** | a rule that steps in while a session or a builder is working | 318 |
| **Lane** | what happens to finished work between the hand-in and main | 805 |
| **Task handling** | how a task is filed, kept, ranked and given to a builder | 355 |
| **Check** | a test, or a program that passes or fails the work | 244 |
| **Review** | a judgment made by an agent, and when one is owed | 233 |
| **Rule text** | the written rules and guides that people and agents follow, and what we write in the record without a new search | 264 |
| **Research** | a search of the internet for sources we do not have | 53, by its older, wider meaning |
| **Map** | the map and building engine, and what it draws | 16 |
| **Measurement** | finding a figure, or the tool that finds it | 101 |
| **Speed-up** | the same result, faster or cheaper | 79 |
| **Token-efficiency** | the same result, with fewer tokens read or written by a session or an agent | not counted: added later |
| **Move** | the same thing in a new place, split, renamed or deleted | 307 |

The counts are a tool's reading of each task's line and are rough (see "How this was settled"). They add up to more than 1,948
because a task can be of several types.

A **shape** belongs to a whole feature, not to a task. It says how the feature goes from start to end. See
[shapes.md](shapes.md).

## Each type

"Signs" are the paths, commands and words that show the type without anyone judging it. The examples are real finished tasks.

### Hook

A hook runs by itself when a session or a builder uses a tool, sends a message or tries to stop. It can refuse, change or answer
what they were doing. If someone has to run a command to get the answer, it is a Check instead.

- **Signs**: a `src/guards/` folder under `rust/guard/`, a name ending in `hooks`, the word "hook", `PreToolUse`,
  `UserPromptSubmit`, "pool-idle Stop", `make-only`, `shared::tree`. No sign: any other path under `rust/guard/shared/`, which the tools
  behind `make` read too, and `tests/hooks/`, `scripts/hooks/` and `make hooks-test`.
- **Examples**:
  - 477 T180: the hook that runs on each of the GM's messages took over a minute and its answer was thrown away.
  - 467 T22: a question already checked and kept was refused again when it was asked in other words.
  - 467 T60: the hook that limits waiting rewrote a command and broke its loop.

### Lane

Carrying, testing, sending back and landing work, from the hand-in on. Before the hand-in it is Task handling.

- **Signs**: `rust/gate/crates/land`, `make land`, `make carry`, `make file-staged`, `builder-done`, and
  the words "correctness tier"; and "lane", "landing", "hand-in" and "fix-up" in the line's first 200 characters. "Lane" is no sign where the line is of the maps,
  whose villages have lanes too: a kind ending in `/map`, a path of the engine, or a word such as "village", "farm" or "cart".
- **Examples**:
  - 468 T83: a hand-in took only the last commit and lost the one under it.
  - 486 T05: the hand-in itself ticks the task's box.
  - 468 T174: two branches that changed one task list stopped the carry instead of being joined.

### Task handling

The task lists and their archive, the order of work, the builders' trees and the brief a builder starts from. The run list and the start of
a builder are here, though the lane's runner does it (S1711).

- **Signs**: `rust/gate/crates/task`, `rust/gate/crates/pool`, `rust/gate/crates/archive`, `make task-add`, `make task-tag`,
  `make tick`, `make prioritize`, `make queue-add`, `pool-run`, `pool-hold`, `builder-` followed by `queue`, `pool`, `brief`,
  `tree`, `next` or `count`, `speckit`, `plan-done`, `tasks-done`, `run-dispatch`, and the words "run list", "scheduling" and "pool
  tree".
- **Examples**:
  - 486 T04: a task that waits for another starts only once that one is on develop.
  - 477 T453: one refused brief left five free trees idle, with 26 tasks listed.
  - 468 T49: a task mending work not yet promoted was given a tree that lacked that work.

### Check

Tests, the build that runs them, and every program that answers pass or fail. If an agent gives the answer, it is a Review. A test of the
lane's code, the kept builds and what a run compiles are Check, even where the lane runs them (S1711).

- **Signs**: `rust/gate/crates/checks`, `rust/gate/crates/rustc`, `builder-checks`, `crate-checks`, `make quick`, `make static`,
  `tests::`, `clippy`, `opt-level`, `md-size`, and the words "coverage", "lint", "flaky" and "test binary".
- **Examples**:
  - 467 T28: a check took the path of a code folder for a retired research page.
  - 462 T638: tests that failed now and then because starting git failed on a busy machine.
  - 489 T80: run only the tests that reach the change (also Speed-up).

### Review

The agents that judge work, what they are given to read, when a review is owed, and how its verdict is kept.

A verdict that is lost or misread, a check owed to the wrong hands and a self-assessment of a process decision are Review, not Task
handling or Measurement (S1711: the type most often missed).

- **Signs**: `.claude/agents/`, `.claude/workflows/`, `rust/gate/crates/reviews`, `rust/gate/crates/review_owed`,
  `rust/gate/crates/review_ledger`, `rust/gate/crates/arbiter`, `rust/gate/crates/plan`, `spec-cycle`, `spec-amend`, `spec-fidelity`, `escalation-check`, `tier-cycle`, and the words "plan
  review" and "tier review".
- **Examples**:
  - 474 T14: a reviewer's bundle came without the decisions the plan cited.
  - 477 T390: keep one drafting agent through the rounds of a spec review (also Speed-up).
  - 477 T502: a fix that must be made is never put to the GM as a question (also Rule text).

### Rule text

The process decisions, the guides, the instructions builders read, and the record of the GM's rulings. What counts is that someone
will act on the words. A comment in code is not this, unless it names a process decision.

Documentation in the research record is here too: a page reworded, joined or corrected, a finding written down from a source we already
hold, a figure looked up in our own archive. Nothing new is searched for, so it is not Research.

- **Signs**: `docs/process/`, `CLAUDE.md`, `docs/instructions/`, `process-format`, a kind that is
  `docs`. In the record: `research/questions/`, `research/sources/`, a brief named `briefs/c<n>`, where the line asks for no new search.
  No sign: the name of a process decision, or the path of its folder or of an audit. Most lines that hold one only say which rule the
  code serves.
- **Examples**:
  - 486 T24: a ruling's page still described the old way a box was ticked.
  - 485 T37: the conversion procedure did not say how to cite a decision in a protected file.
  - 483 T29: four rules on what a process decision must record were written into its format.
  - 480 T10: two corrections the checks asked for on the page of teapot prices.
  - 474 T11: two true statements whose footnotes did not quote the line they rest on.

### Research

New research alone: a search of the internet for sources we do not have yet. The GM, 2026-12-25: "research tasks should be limited to
doing new research, i.e. doing internet searches for new academic papers and wikipedia articles, etc. Looking things up in our existing
corpus shouldn't count as research - that's documentation."

So these are not Research, and each takes the type it is by:

- Writing in the record from what we hold, or looking something up there: Rule text.
- A tool of the record or the archive that says whether something is right or was fetched: Check.
- A check of a page, a quotation, a translation or a claim by an agent, and when one is owed: Review.
- The program that starts and watches page sessions: Task handling, or Lane from the hand-in on.

- **Signs**: "research pass", "search pass", `research-pass`, "search the web". A path in the record or its tools is no sign.
- **Examples**:
  - 454 T04: what sea freight cost.
  - 417 T29: 247 choices in the map code that nobody had looked up, put through search passes.

### Map

What the engine draws, and the claims in its code about why.

- **Signs**: `rust/phases`, `rust/building_maps`, `building-programs`, `impl-drift`, a kind ending in `/map`.
- **Examples**:
  - 474 T05: the engine refused to seat a building in a pond's reeds, on a ruling nobody had recorded.
  - 474 T50: the choice of a country shrine's dedication carried the wrong research label.
  - 478 T05: the claim about a cart's way to the granary did not say what the code does.

### Measurement

The result is a figure someone will rely on, or a change to a tool that produces such figures. A figure quoted only as a reason for
the task does not make it one. Nor does work that reads and sorts, as notes gone through one by one:
that is the type of what is read (S1711).

- **Signs**: `[measurement]` or `[measure]` on the line, `rust/gate/crates/measure`, `task-time`, `task-progress`,
  `after-measurement`, "MEASURED" in capitals, "measure" followed by what is measured ("measure where", "measure it").
- **Examples**:
  - 477 T661: how long the process code takes to build and test with less optimizing (also Check and Speed-up).
  - 485 T59: where the minutes go when a builder changes only a comment (also Check).
  - 471 T02: the report of where a task's time goes learned to tell two kinds of waiting apart.

### Speed-up

The outcome stays as it was; only the time or the memory changes. It never stands alone, nor do Token-efficiency and Move: the type of what is made
faster stands beside it, and `make task-add` refuses it without. A task that mends the Speed-up list, or a conflict that costs minutes, is
none.

- **Signs**: `[perf]` on the line, the kind `speed`, a stated saving in `min/day`.
- **Examples**:
  - 477 T249: the hook that runs when a session stops took 10 to 33 seconds (also Hook).
  - 477 T691: the process code is built with less optimizing, so it builds sooner (also Check).
  - 489 T90: skip a second review where a tool can judge the small change made since the first (also Review).

### Token-efficiency

The outcome stays as it was; a session or an agent spends fewer tokens on it, because it reads less, writes less, takes fewer turns or is
not started at all. Work that saves time as well has both types. A measurement of tokens spent has it where the figure is there to bring
them down. A step or a wait taken off a builder or an agent is fewer turns, so its task has the type too. A task that only names a number of tokens, as a limit's or a fault's, is none, and neither is one on a guard's escape token or a
place at the compiler.

- **Signs**: "token efficiency", "fewer tokens", "less tokens", "weighted tokens", tokens counted in thousands or millions (`641k tokens`),
  "tokens a day" (or a builder, landing, turn or wake), "prompt cache".
- **Examples**:
  - S1813: the Makefile split, so that one target is changed without reading the rest (also Move).
  - S137: the fifteen costliest hook messages reworded shorter (also Hook).
  - S2502: a step of `make builder-checks` taken out (also Lane).
  - S132: a third plan review goes to the reviewer and not to the round arbiter, which costs twice as much (also Review).

### Move

The behavior stays as it was; the place, the name or the number of files changes. Code or files taken out are a Move too, beside the type
of what they were part of (S1711: missed each time). The danger is always whoever still looks in the
old place.

- **Signs**: the old or new "layout" or "shape", the numbered steps of a migration, and, in the line's first 200 characters, the words
  "split", "moved to", "moved into", "moved out", "renamed", "deleted" and "inventory".
- **Examples**:
  - 484 T13: the guides moved to one folder, sorted by subject.
  - 494 T39: shared code untangled so that it can be split.
  - 479 T01: the process reviewer notes moved out of one feature's folder.

## The shape of a feature

The type says what one task is about. The shape says how the whole feature runs, and in which order. There are four, Overhaul,
Changeover, Target and Research request, and a feature has one of them or none. They have a page of their own, [shapes.md](shapes.md),
which says where each comes from, which have questions, and where every feature since 400 falls.

## How the types stand to what a task already carries

Three labels of a task answer three different questions, and none replaces another. The shape is the feature's and stands above them.

| Label | The question | How many a task has | What hangs from it |
|---|---|---|---|
| **Change kind**: structural, mechanism, local, speed, docs | How far does the change reach? | one | how much follow-up work is expected, and the procedures |
| **The brief's KIND**: fix, measurement, build-half, closing-half, fixup | Where does this builder stop? | one for each builder | the builder's stopping point and its file of rules |
| **Type**, this file | What must be considered? | one or more | the question lists |

**Types cut across the change kinds.** Of the 1,948 tasks, 627 carry a change kind. This is how their types fall, by the signs:

| Change kind | Tasks | Types seen most |
|---|---|---|
| structural | 34 | Lane 23, Move 12, Check 7, Speed-up 7 |
| mechanism | 100 | Lane 52, Task handling 40, Rule text 20, Hook 15 |
| local | 374 | Lane 162, Rule text 76, Task handling 75, Review 62, Hook 44, Check 41 |
| speed | 33 | Speed-up 33, Hook 10, Check 8 |
| docs | 86 | Rule text 66, Move 32 |

Two overlaps are worth knowing:

- **Speed-up** holds every task of the kind `speed`, and more: 7 of the 34 structural tasks are also there to save time.
- The kind **docs** covers measurements, records and documents together. Types part them, because a figure and a written rule go
  wrong in different ways.

**Procedures stay under a change kind**, as the GM asked on 2026-12-12 (485's request.md). A procedure is the steps of work already
understood; a question list is what must be thought about. So a task runs at most one procedure, found through its kind, and is
asked the questions of every type it has. The two procedures written so far both belong under `docs`:

- **Process-decision conversion** is for tasks of the type Rule text. Of the 19 finished conversion tasks, 18 were filed as `local`,
  though, so comparing the kinds would count their cost in the wrong place.
- **Verdict-apply** is one step inside a conversion's close-out. It is never a task, so it carries no kind and no type.

The five sorts of task first named for 485 find their place as follows. Conversion is a procedure. Research and documentation are
types (Research, Rule text). "Tooling" is half of the kind label already (`/tooling` or `/map`). "Implementation" is too wide for
useful questions, and the first five types and Map divide it.

**The brief's KIND** meets the types in one place only: a `measurement` brief is normally work of the type Measurement. The others
say nothing about the subject.

**Fixing a bug is not a type.** The bug could be in any of the eight areas, 312 of the finished tasks already carry a `[bugfix]` tag,
and the kind `local` covers most small fixes.

## What no type fits

Nine finished tasks, found by reading. All 140 tasks read for the sample fit a type, so a twelfth type for the rest did not seem
worth its questions. The nine are:

- The status line and the wake-ups that tell the session and the GM what is going on: 470 T130, 477 T440, 477 T547.
- Plumbing that everything uses: the launcher that picks which build of the tools to run (477 T72, 477 T74), stopping a process
  safely (468 T193), restoring saved state into a fresh copy (474 T10), too many waiting processes (470 T31).
- Reading the log of skipped checks at a feature's end: 358 T14.

## How this was settled

- **The tasks counted**: every task ticked in `specs/` at develop `ccec266925` (2026-12-19) and not yet ticked in the last commit of
  2026-11-30 (`e12a5a6715`), 2,445 in all. Left out are 497 that were withdrawn or only moved to another feature. That leaves 1,948.
- **The sample read**: 100 tasks, 20 drawn at random from each change kind. Only 627 of the tasks carry a kind, so 40 more were
  drawn from the other 1,321. The 100 were read to the end of their lines, and the 40 to the first 900 characters.
- **The types of the 100, by reading**: Lane 36, Speed-up 30, Rule text 27, Check 19, Task handling 17, Hook 12, Review 10, Move 6,
  Measurement 4, none for Research or Map. 49 have one type, 41 two and 10 three. An even draw over the kinds shows more Speed-up
  than there really is.
- **The signs**: looked for in a task's tags and its first 160 characters, and in the whole line only when that shows none. Further
  in, a line mostly names other work as background.
- **How far to trust the signs**: over the 140 tasks, reading gave 215 types. The signs found 176 of them, missed 39, and
  added 37 that reading did not give. They were adjusted on these same tasks, so on new ones they will do somewhat worse. They miss
  most often on Hook, Check and Review. They are good enough to suggest a task's types, not to settle them alone.
- **Tasks with no sign**: 98. Reading how each begins, 89 fit a type after all and nine do not. The roughly 1,700 tasks
  that show a sign and were not read could hide a few more.
- **Thin evidence**: map work was set aside during this time, so Research and Map rest on few tasks.

## What the GM is asked

1. **Are these the right types?** For fewer, Research and Map are the first two to join, as the least used; Check and Review come
   next. Joining them would put questions about sources beside questions about drawing, and questions about programs beside questions
   about agents.
2. **Is it right that procedures hang from the change kind and question lists from the type?**
