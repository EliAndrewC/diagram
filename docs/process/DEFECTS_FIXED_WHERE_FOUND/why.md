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
- **`end_named`: nothing mechanical can see a defect that was noticed and not mentioned**, so the question is put where the work ends.
