A session that has traced a defect knows more about it than anyone will later. Left alone, or put to the GM as a question, that
knowledge is lost and the defect stays.

- **`fixed_here`: the cause is in view and the tests are open.** It covers the code being worked on and stops there, because a fix
  in other files brings conflicts and reviews the work at hand did not need.
  - An old defect does not stop a push, which is another rule's matter. It is still owed an end once somebody has seen it.
- **`filed_same_turn`: a finding kept in a message is gone when the message scrolls away.** An edge case is filed and not fixed, since
  a slow fix of a rare case holds up work that is ready.
- **`known_first`: new code built on a known fault is built twice.** It was said of a port in steps, where each step stands on
  the last, and applies to work in that shape.
- **`redesign_deferred`: an architecture changed in passing has had no design.** What its task must carry is what the next
  session could not rebuild without tracing the defect again.
- **`cost_is_no_reason_to_leave`: a small fix skipped for its overhead shows that the process is at fault, not the fix.** If small faults
  are left because any fix is a burden, the tools only get worse. The cure is to make a small fix cheap.
  - It decides that the fix will be made, not when. The record may be an open task or a list kept for the process reviewer, which holds
    each defect as it was filed, so that the list can wait without standing as open work. `docs/process/reviewer-notes/small-fixes.md` is one.
  - A task that repeats another, or that names no defect, holds nothing to keep and is closed.
  - Nothing refuses a breach: `make task-withdraw` asks for a reason and does not judge it.
- **`end_named`: nothing mechanical can see a defect that was noticed and not mentioned**, so the question is put where the work ends.
