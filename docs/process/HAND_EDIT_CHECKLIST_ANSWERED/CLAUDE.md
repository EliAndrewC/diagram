A fix made by hand answers a checklist of its own before its first edit, and is not filed without the answers

A hand fix is one made with no builder and no plan section. Its questions are the nine of `docs/process/hand-edit-checklist.md`.

- `answered_before_edit`: each question is answered in a line before the first edit. The coordinating session's own filing scripts
  refuse a fix whose nine numbered answers are not beside it. Instead: read the fix against each question and write the lines. No escape.
- `judged_by_what_it_should_take`: a fix says what the work should take, from the bare work timed alone or its operations counted, and
  how far above that it stands. One still more than ten times above is not done: the answer says so, and what is left.
- `kept_exception_told_to_gm`: an exception to a standing rule, found or brought in, either goes, or the GM is told of it, with its reason and
  its cost, before the fix is filed. A comment in the code is not his agreement.
- `small_or_not_by_hand`: a hand fix has one cause, is small and names the tests that cover it. A fix of what every session runs through
  (the hooks' launcher, the dispatcher, the gate's launcher) has its whole suite run. Anything larger is a task.
- `branch_users_paused_first`: before a fix moves a branch another process is working from, that process is paused.
- `seen_working_live`: a fix names the figure or the record that will be looked at once it is live, and when. Filed is not fixed.

The questions on the cause, on what hides a fault and on where else it stands ask `docs/process/FAULT_FIXED_AT_ITS_CAUSE/`.
