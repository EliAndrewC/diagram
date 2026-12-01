# 468 T01 and T04, checked first: T01 overtaken (461 T30, 451 T254, 451 T289, 462 T628); T04's second half done by 451 T359, its first half still open and built here

Load this file when: you are closing or reopening 468 T01 or T04, or weighing whether a landing can still carry a plan section
without the filed line of a task it names, or whether the first tier names an assert's message on a line of its own.

Checked 2026-12-01 by the 468 T01,T04 builder in `diagram-backlog-b1` (develop e490795876).

## T01: a landing's sections without the filed lines they name - DONE by 461 T30, with 451 T289, 462 T628 and 451 T254

The line: land-alone committed a landing's plan sections but not the filed line of an open task they named (T118, filed by a
running builder, uncommitted in the clone), so the worktree's `make decide` refused "T118 is filed in no tasks.md or tasks-done.md";
and its cheap refusals read the clone's one active mark more than once, so a task-start during them moved it ("held by T89").

- **The route is gone**: 04318d9cf5 (461 T30, 2026-11-29 15:18Z) removed `land/alone.rs` and `land-alone.sh`; nothing stages a
  landing's sections apart from its boxes any more (`git grep land-alone` names only history comments and the kept lock-file and
  `L7R_LAND_ALONE` names).
- **Where a box and its section are written, they travel together**: a builder files in its own tree (7bc6f40770, 451 T289) and its
  hand-in carries the box and its section in its one commit; the coordinator's filing goes through `make file-staged`, which since
  3190466eae (462 T628) files the plan sections task-add wrote with the boxes (`land/file_staged/sections.rs`).
- **The mark read**: marks are per task per tree since 6fdcf55e5b (451 T254); the ready ruling reads the delta and the tasks, never
  which task a mark names (`land/ready.rs`, 451 T101), and at hand-in the mark's hold is not asked at all (`land/cheap.rs`, the
  `filter(|_| base.is_none())` loop), so a task-start during the refusals moves nothing.
- **Measured** (this session's transcripts, `~/.claude/projects/-diagram/**/*.jsonl`, every tool result carrying
  "T<n> is filed in no tasks.md or tasks-done.md", the task line's own T118 and the test fixtures' T998/T999 excluded): 14 such
  refusals from 2026-11-22 to 2026-11-28T15Z (the last naming T117), **0 since 461 T30 landed** (2026-11-29T15:18Z to this check,
  about 2.5 days of landings). Every later hit is a quotation of the task line itself.
- **What would reopen it**: a route that commits plan.md sections without the tasks.md lines filed beside them.

## T04, second half: `make task-unstart` - DONE by 451 T359

2207da07bc (451 T359) built `make task-unstart F= T=` (Makefile `task-unstart:`): a tree's start mark undone, an unstart row logged
that every reader of the start log takes with its start as no start, another tree's mark refused naming the command to run there.

## T04, first half: the first tier names a hand-written assert message on a line of its own - STILL OPEN, built here

- **Why it was open**: `make builder-checks` runs `format --changed` (`rustc/fmtfile.rs`, 462 T586), whose assert check (451 T114,
  `assertline::created`) compared the file before and after rustfmt only, and only where rustfmt changed it. A builder who wrote
  `assert_eq!(\n got,\n want,\n "msg"\n);` already formatted was told nothing; the batch gate's coverage then named the message line.
- **Red first**: `a_changed_run_names_an_assert_message_written_on_a_line_of_its_own_though_already_formatted` got `(0, "")` on the
  old code (want: red, naming `rust/a/src/k.rs:14`).
- **Built**: the builder tier judges each changed file's message lines against the file at the tree's HEAD (empty for a new file),
  so a message the tree made - by the pass or by hand - is named with its file and line and the fix, and one HEAD already had is
  not. `make format FILE=` keeps judging against the text before the pass (T114's behavior).
