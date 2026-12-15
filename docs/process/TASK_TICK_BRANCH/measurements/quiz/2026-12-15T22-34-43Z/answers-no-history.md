## Q1
answer: The tick is refused before anything is read, because in a builder's pool tree a builder's tick is its hand-in's. It should hand in with `make builder-done`, which ticks the task inside the hand-in's one commit. A task built inside the hand-in is named with `ALSO=`.
from: ident/why.md (tick_filed_to_staging), ident/CLAUDE.md

## Q2
answer: A refused tick refuses the whole hand-in. The tree is put back as a refused apply leaves it, and staging never holds the work without its tick. The builder answers the refusal the hand-in prints (for example, finishes the owed plan section) and runs `make builder-done` again.
from: ident/why.md (tick_in_hand_in)

## Q3
answer: No. `make land` ticks nothing, and it asks a lane batch no tick check. A box still open at a landing is one handed in before the hand-in carried its tick. The landing says so once, and the session owes the tick, which it writes with `make tick F= T= NOTE=`.
from: ident/why.md (promotion_ticks_nothing and landing_ticks_nothing), ident/CLAUDE.md

## Q4
answer: No, A is not offered. A `waits=` is met by B's box on develop, not on staging, so the wait stays unmet until the promotion puts B on develop. B is not offered again. The open boxes the queue offers stay staging's, and B's box is ticked there.
from: ident/why.md (waits_read_develop), ident/CLAUDE.md

## Q5
answer: The revert unticks the task. Its box goes back open where the tick took it, in task order. Its archive part is taken out, and a part left empty is removed. Its plan section goes back into the open plan, so the repair's re-tick finds its Approach there. The tick is sought in the ejected commit itself, since a hand-in carries its tick. If a tick is not found, the task stays ticked, is named `ticked`, and its repair is held open. If the untick cannot write, the whole eject stops.
from: ident/why.md (eject_unticks), ident/CLAUDE.md

## Q6
answer: No. The promotion and the direct route onto main write no tick. They write no commit of their own for it. The tick is already in the hand-in's commit and arrives with the work.
from: ident/CLAUDE.md (promotion_ticks_nothing), ident/why.md

## Q7
answer: cannot tell. The files do not name 477 T198. They say only that the done-on-develop line is the GM's interim ruling of 2026-12-08, and that a process review the GM named on that date is to rule on it. The T198 detail is in history.md, which this bundle leaves out.
from: ident/why.md, ident/ident.json

## Q8
answer: cannot tell
from: not in the files I was given

## Q9
answer: The files give this reason. A box written in a commit apart from its work can disagree with it. A revert of the work leaves the box ticked, and a merge can keep the open line beside the archived tick. So the tick now rides inside the hand-in that carries the work and goes wherever that commit goes. A separate tick by the promotion could only write the record twice. The files do not describe 486's own account of the switch.
from: ident/why.md

## Q10
answer: Once a hand-in ticks on staging, a wait read on staging would be met before the correctness tier passed the work. That is earlier than the GM's ruling's moment, which is done when the work reaches develop. So the wait's read moves to develop, and only that read moves. By implication, T04 had to land first so that the hand-in tick (T05) would not make waits met early. The files do not state the ordering reason in so many words.
from: ident/why.md (waits_read_develop)

## Q11
answer: cannot tell. The files do not say why the ident was kept or what the rewrite had to say. They show only that the ident TASK_TICK_BRANCH now holds the new mechanism, with the label RULED and a summary that a task is done when ticked on develop, inside its hand-in.
from: ident/ident.json

## Q12
answer: Not stated outright. By implication: once a hand-in carries its tick, an untick of later ticks alone would leave the box ticked over reverted work. So the eject has to untick a tick found inside the ejected commit itself before hand-ins carry their ticks. The files give no explicit ordering account.
from: ident/why.md (eject_unticks)
