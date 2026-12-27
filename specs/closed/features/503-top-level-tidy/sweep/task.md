# T06: the CLAUDE.md files of the task crates and the plan crate, claim by claim

Load this file when: you ask how a line of `rust/gate/crates/task*/CLAUDE.md` or `plan/CLAUDE.md` was checked, or why one left it (feature 503
T06, 2026-12-22, read at c8b603a644). The seven files were 58,030 bytes; they are 12,291. What belongs in a module's comment is in
`task-moves.md`.

## What was wrong with them

Each was a table with a row for each task that had touched the crate: what changed, why, the incident and the tests' names. None listed its
files. They are now lists of files, each with when to open it, in the form T04 gave the land crates.

## How the old rows were checked before they were cut

The 131 rows were compared with the code in three passes:

1. Each task number was looked for in the modules its row names, then in the seven crates, then in every gate crate. None was found nowhere. Two
   stand in another crate alone: 477 T121 (the research boxes' rule, now in `checks`) and 495 T92 (`comment_form`, now in `core`).
2. Each name in backquotes was looked for in the gate crates' code. What was not found was a module's or a test's path, a pattern of the row's
   own (`make pool-hold TASKS= REASON=`), or a name of the guard's crates written with its path (`l7r_lane::pool_hold::run::kinds`), which this
   search did not cover.
3. Each clause of six words or more was compared with the comments and messages of its crate and of the modules it names, 45 words at a time,
   by the words it shares. The clauses that shared under two in three, some 60, were read; those the module's opening comment did not plainly
   answer, some 25, were looked up in the module's code. A clause the words matched was not read again.

No passage was found that neither the code nor its comments hold. What the reading found instead is comments that are no longer true: `task-moves.md`, seven of them.
No row held a `PROCESS:` comment.

## False, and corrected or cut

- `task`'s row on `lane_door.rs`: the binary answers it in `rust/gate/src/lane_steps.rs`. `git log` shows the file moved by 499 T38;
  it is `rust/gate/programs/lane/src/lane_steps.rs`.
- `task_add`'s rows on 484 T59 ("the tick's archive step before any filing") and on `rolled` (477 T328): both undone by 477 T588, whose row stood
  under them. `task_add.rs`, line 511: a filing writes the box and the section alone.
- `task_base`'s row on `open_tasks.rs`: `rolled` in `task_add.rs`. No such function is there.
- `task_tick`'s long row, and `task_add`'s row on `in_flight.rs`: broken in the middle of a sentence, and most of each about modules of
  `task_add`, `task_brief` and `task_tree`.

## What was cut as not needed

- The opening of each file (which crate it was split from, the rule on adding rows): history, and the rule that made the files grow.
- The "builds on" column: `Cargo.toml` says it, and `rust/gate/CLAUDE.md` says it again.
- The tests' names: a module's tests are in `tests.rs` or `tests/` beside it. Kept: `builder_done/tests/bare.rs` as the form of a new test, since
  a session would otherwise copy one that starts git.

## The new files

- Every module was listed and its opening comment read. A script compared the names both ways: no file named is missing, and the modules not named
  are the bare `lib.rs` files, tests' helpers, and seven under a parent that is named.
- Every `make` target named was looked for in the Makefile, and found.
- `task`: `lib.rs` read whole; the dependencies of all seven read in their `Cargo.toml` (`task_base` names no other task crate, and no task
  crate names a lane crate).
- `task_add`, "a filing writes its box and its plan section and nothing else": `task_add.rs`, line 511, and `wrote.rs`. A conversion's queue
  entry, the one more thing, is said at `procedure.rs`.
- `task_tick`, "follows and not the tier in force": the head of `tick/briefed.rs`.
- `task_brief`, the guard's folders: both listed. Who shares `offered.rs`: its head, and `lane_dispatch/src/offer.rs`.
- `task_tree`: the head of `builder_tree.rs`, read. Feature 463's move is made: `tasks.md` there has no box open but the GM's review.
- `plan`: the verbs of `plan.rs`, listed from line 497 on.
- Nothing under `scripts/`, `.claude/`, `rust/guard/` or the Makefile quotes these files (`git grep` for each path). Two tests name
  `plan/CLAUDE.md` by its path alone, as an example of a file that counts as code; neither opens it. `land_filing/src/guides.rs` moves the rows of
  a table headed `| crate | look here when | builds on |`; these files have none.

## Folders passed over

- `task_brief/src/builder_brief/`, `builder_done/`, `builder_queue/`, `pool_hold/`: listed in the crate's file by what they do.
- `task_tree/src/builder_tree/` (32 modules), `dones/`; `task_add/src/task_add/`; `plan/src/plan/` and its `procedure/`, `lint/`, `bundle/`:
  the same.
- `task_tree/src/builder_tree/layout/`: feature 463's move, made; `layout.rs` opens with what is there.
- `task_tick/src/`, `task_base/src/`, `task/src/`: one flat folder each, which the crate's file is about.
- The `tests/` folders: each file is named for the module or the case it tests.
