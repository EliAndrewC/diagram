## Told which task a filing could ride on (2026-12-06, 477 T25)

- **Weighed**: each small fix a task of its own; folding left to the filer, who is told; or folding required or made the default (RN-094).
- **Rejected**: each its own, with nothing said: in one feature's run of 33 filings the smallest took about 3 minutes to build and still
  cost a builder 80,000 to 120,000 tokens.
- **Taken**: `told_never_refused`, for the reason `why.md` gives there. Answers RN-094 with `told_never_refused`.
  Answers RN-182 with `told_never_refused`.
- **Reopens**: the process review's answer on when folding is required or the default (RN-094).

## The note written by the tool (2026-12-06, 477 T26)

- **Weighed**: the filer withdrawing the task and writing the note by hand, or a filing that writes it.
- **Rejected**: by hand: the note would miss what a filing has: the lock, the in-flight mark, the commit onto `staging` and the carry's rule
  for a line under another box (477 T26's line), and `make quick`'s checks (the opening comment of `fold/into.rs`).
- **Taken**: `note_adds_no_task`. Answers RN-094 with `note_adds_no_task`. Answers RN-182 with `note_adds_no_task`.
- **Reopens**: a task given more notes than its builder can build in one brief.

## A note its builder never saw (2026-12-06, 477 T37)

- **Weighed**: a note under a task being worked left to that task's tick, or kept open past it.
- **Rejected**: left to the tick: it was archived with the task, marked done and never built.
- **Taken**: `late_note_kept_open`.
- **Reopens**: a note found archived with its task and not built.

## A note filed after the hand-in, and one the builder had (2026-12-06, 477 T42)

- **Weighed**: the late mark as 477 T37 left it, put on at the filing alone, or two cases more: a note filed once the task was handed in
  and before its tick, and a late note that the builder's tree held.
- **Rejected**: the mark at the filing alone: the first note was still archived unbuilt, and the second became a task though it was built.
- **Taken**: `late_note_kept_open`. The tick keeps open a note the hand-in's commit does not hold, and the hand-in takes the mark off one
  its tree held (commit 9744a55516).
- **Reopens**: a note archived unbuilt, or one built and still made a task. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T40)

- **Weighed**: `TASK_ID_FROM_ONE_WRITER`, `BUILDER_BRIEF_FROM_TOOLING`, `BUILDER_SCHEDULING_POLICY`, `EDGE_FINDING_CARRIED_AS_TASK`, or an ident
  of its own.
- **Rejected**: `TASK_ID_FROM_ONE_WRITER`, whose survey group held this finding: they share a command and no reason.
- **Rejected**: `BUILDER_BRIEF_FROM_TOOLING`: its three jobs bound how much is folded, not whether a filer is told.
- **Rejected**: `BUILDER_SCHEDULING_POLICY`: it orders tasks already filed.
- **Rejected**: `EDGE_FINDING_CARRIED_AS_TASK`: it says that a review's finding does not hold up a batch.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - 45 notes folded since the rule was made, beside 3,476 task lines added on `develop` in
    the same days; 8 late notes were kept open as tasks.
- **Reopens**: a rule of the folding found in the code that this card does not hold.

## A note under a standalone task (2026-12-25, 525 T01)

- **Weighed**: a second report of the same failing test filed as a task of its own, or as a note in the first one's standalone task.
- **Rejected**: a task of its own: two builders would look for one cause.
- **Taken**: `note_adds_no_task`, now with `FOLD_INTO=S<n>` and no `F=`.
- **Reopens**: a note under a standalone task that its builder did not see.

## A note under a line is refused (2026-12-25, 498 T36)

- **Weighed**: a note still written under a task that is a line of `tasks.md`, or into a task's own file alone.
- **Rejected**: under a line: every open task is a file since 498 T13, and nothing is to write lines once their readers go (498 T36's plan
  section).
- **Taken**: `note_adds_no_task`, the note in the task's file.
- **Reopens**: nothing foreseen.

## A late note's own task read by every tool (2026-12-27, S1878)

- **Weighed**: a further attempt after 477 T37 and 477 T42, not enough because a standalone task's lettered id was read by no tool: that id
  read as a feature's is, or the kept note given the next free number.
- **Rejected**: the next free number: the tick does not hold the lock under which numbers are given, and one note ticked in two trees would
  become two tasks.
- **Taken**: `late_note_kept_open`, unchanged. The tick had named the task `S1870a` and every tool that asks for a standalone id took digits
  alone, so `make task-files` called it malformed and `make tick` could not close it.
- **Reopens**: a tool found that reads `S<n>` and not `S<n><letter>`.
