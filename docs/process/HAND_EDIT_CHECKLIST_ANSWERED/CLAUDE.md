A fix made by hand answers a checklist of its own before its first edit, and is not filed without the answers

A hand fix is one made with no builder and no plan section. Its questions are the ten of `docs/process/hand-edit-checklist.md`; the tenth
is `PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_asked_too`, which no filing is refused for yet.

- `answered_before_edit`: each question is answered in a line before the first edit. The coordinating session's own filing scripts
  refuse a fix whose answers to the first nine are not beside it. Instead: read the fix against each question and write the lines. No escape.
- `judged_by_what_it_should_take`: every hand fix, for speed or not, is held to `TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out`. The
  bare work timed alone serves as well as the arithmetic. One not finished by that rule says so, and what is left. One that changes no
  time says so.
- `kept_exception_told_to_gm`: an exception to a standing rule, found or brought in, either goes, or the GM is told of it, with its reason
  and its cost, before the fix is filed. Once he is told it may be filed, with no wait for his answer; a comment in the code does not tell
  him.
- `small_or_not_by_hand`: a hand fix has one cause, is small and names the tests that cover it. A fix of what every session runs through
  (the hooks' launcher, the dispatcher, the gate's launcher) has its whole suite run. Anything larger is a task.
- `branch_users_paused_first`: before a fix moves a branch another process is working from, that process is paused.
- `seen_working_live`: a fix names the figure or the record that will be looked at once it is live, and when. Filed is not fixed: where the
  figure shows no change, the fix is not done.

Nothing refuses an answer for what it says, and no rule here has an escape. The checklist gives no other way for a fix that no test covers
or a process that cannot be paused.

The questions on the cause, on what hides a fault and on where else it stands ask `docs/process/FAULT_FIXED_AT_ITS_CAUSE/`.
