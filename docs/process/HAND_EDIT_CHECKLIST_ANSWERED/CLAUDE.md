A fix made by hand answers a checklist of its own before its first edit, and is not filed without the answers

A hand fix is one made with no builder and no plan section. Its questions are the ten of `docs/process/hand-edit-checklist.md`; the tenth
is `PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_asked_too`.

- `answered_before_edit`: each question is answered in a line before the first edit. `make file-staged` stops, `staging` unmoved, on a
  commit of the coordinator's tree that changes what our process runs on (code, and any page that is no record) and has no answers kept.
  Instead: read the fix against each question, write the lines, then `make hand-fix COMMIT=<commit> ANSWERS=<file>` and `make file-staged
  COMMITTED=1`. The answers go with the commit where the filing gives it a new id. No escape.
  Not asked: a hand-in, a commit of a tool, the coordinator's own files, an entry in the old decisions' pages, and the pages a dispatch
  writes in its paperwork tree. Code there is asked for.
- `judged_by_what_it_should_take`: every hand fix, for speed or not, is held to `TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out`. The
  bare work timed alone serves as well as the arithmetic. One not finished by that rule says so, and what is left. One that changes no
  time says so.
- `kept_exception_told_to_gm`: an exception to a standing rule, found or brought in, either goes, or the GM is told of it, with its reason
  and its cost, before the fix is filed. Once he is told it may be filed, with no wait for his answer; a comment in the code does not tell
  him.
- `small_or_not_by_hand`: a hand fix has one cause, is small and names the tests that cover it. A fix of what every session runs through
  (the hooks' launcher, the dispatcher, the gate's launcher) has its whole suite run. Anything larger is a task. Its size decides, the lines
  it changes and the testing it needs, and whoever makes it says so. What it affects never holds it back, and decides only how closely the
  next promotion is watched.
- `branch_users_paused_first`: before a fix moves a branch another process is working from, that process is paused.
- `seen_working_live`: a fix names the figure or the record that will be looked at once it is live, and when. Filed is not fixed: where the
  figure shows no change, the fix is not done.

Nothing refuses an answer for what it says, and no rule here has an escape. The checklist gives no other way for a fix that no test covers
or a process that cannot be paused.

The questions on the cause, on what hides a fault and on where else it stands ask `docs/process/FAULT_FIXED_AT_ITS_CAUSE/`.
