A check waits for its task's decisions, and what it checks is frozen while it runs

- `decided_first`: a record check, a review check or `impl-drift` is refused at dispatch until its own task's decisions hold a CLEAR
  verdict (`make decide F= T=`); a task with no plan section owes none. A check that names no task is judged on the started one and told
  to name its own. `DECIDE_OK="<reason>"` in the prompt.
- `page_frozen`: an Edit or Write of a question page, its notes or a pop-up is refused while a check on it runs. Wait for the round.
- `round_edits_alone`: once every check of the round has returned, only the EDIT blocks they proposed go in, by `make apply-edits
  FROM=<reply>` or by hand within a block, until the checks are answered (`make record-checked`). A reply that
  cannot be read before its command runs (a `$(...)`, a file not written yet) is refused while any page's round is open.
  `make apply-edits` asks `page_frozen` and this rule itself too, so a call inside a script's file is held.
- `round_not_resent`: a check already in a page's round is not sent again while a check of that round runs.
- `silent_check_closed`: `make check-closed SUBJECT= REASON=` closes a check silent past 90 minutes, logged; `AGENT=<id>` one the
  session stopped.
- `plan_text_held`: a write that would change a plan section or block under review is refused, in the tree the review reads. No escape:
  wait for the review.
- `held_text_restored`: held text a call changed all the same is written back when the call ends, and the call is told what was.
- `dead_hold_dropped`: a hold whose review never launched (60 s), never returned (30 minutes) or has finished by its agent's own
  record holds nothing.

`FREEZE_OK="<reason>"`, in the edit, the command or the prompt (for a script's `make apply-edits`, in its environment), passes `page_frozen`, `round_edits_alone` and `round_not_resent`.
