# The habits of a task at work
<!-- PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind -->
<!-- PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain -->

Load this file when: working on any task, whatever its domain; no tool asks these. The numbers are those they had in part C of the approach checklist
of the project's own work, from which they came on 2026-12-28 (F532.T15); the habits that only that work needs are still there. `audit #n` is
pitfall n of `F385/audit.md`, and a bare `T<nn>` is a task of that feature (`retro.md` beside it).

2. **The fast test that catches it now.** Run per change the quick tests that would fail at the gate, so a failure surfaces
   in the wave that made it, not at the batch's close (audit #6: one test stale since wave 57) - and `make quick` before every
   `make done` (T01: a lint red gate the quick suite would have caught).
4. **New work or a changed reading of the GM's words goes in the turn's final message**, never only mid-stream (audit #9).
5. **A tripwire is read before it is obeyed.** When a round cap fires, check first that the owing diff changed visible words of
   this unit and that the rounds counted are this feature's: of 106 round-cap accepts, 27 were owed only by a later
   edit and 13 by a counting or bundle error (audit #13). A tripwire that fired on tooling error is a tooling fix, made then.
6. **Nothing is written to the tree while a gate runs** - not a record, not a ledger row, not a fix to the wait itself; queue it
   and write it after the verdict (T01: two gates voided by a write during the run).
8. **Times in a log are read from the event log, never written from memory** (T03: a decision log an hour off, caught by the
   hourly step-back): a retro's decision log starts from the skeleton `make feature-report F=<n>` prints for the task
   ("Each task's decision-log skeleton", F385's amendment 4, FR-016), its last column filled in.
9. **Every defect seen has an end.** Each one met on the way is fixed here with its test, or filed as a task in the same turn, and is
   named in the final report either way. Which were met, and where did each go?
   <!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.end_named -->
10. **What passed before this change and fails after it?** A test, an output, a rate, compared with the unchanged code in a detached
   worktree. Each one is mended, or the change is taken out, or the round arbiter has waived it; none lands otherwise.
   <!-- PROCESS: NO_KNOWN_REGRESSION_LANDS.regression_asked -->
12. **A count, a search or a script before reading.** Can a tool's own output, a search or a short script answer the question, or most of
   it? Then read only what that leaves. (*9,507 tests were timed from the test tool's own output, and the source was read for the 30
   slowest alone* - 477 T624.) Answers RN-203.
   <!-- PROCESS: TASK_APPROACH_ANSWERED.mechanical_first -->
   <!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note -->
13. **A remedy written into a task's line is a design choice.** The line says what else was weighed and why this is better, or it names the
   trouble and leaves the remedy open. The plan's section says it where the line does not, and its reviewer asks for it. (*A line had filings
   wait while a spec was being worked on. The GM saw at once that they could be taken as a builder's work is, with no wait* - 477 T355.)
   Answers RN-186.
   <!-- PROCESS: TASK_APPROACH_ANSWERED.line_remedy_weighed -->
