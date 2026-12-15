## Q1
answer: The tick is refused before anything is read, because in a builder's pool tree a builder's tick is its hand-in's. The builder should hand in with `make builder-done` instead, naming any task it built inside with `ALSO=`. The hand-in then ticks the task in its own commit.
from: ident/why.md (tick_filed_to_staging); ident/CLAUDE.md

## Q2
answer: The refused tick refuses the whole hand-in. The tree is put back as a refused apply leaves it, and staging never holds the work without its tick. The builder answers the refusal the hand-in prints (for example, it finishes the owed plan section) and runs `make builder-done` again.
from: ident/why.md (tick_in_hand_in)

## Q3
answer: No, the landing does not tick it. `make land` ticks nothing and asks a lane batch no tick check. A box still open at a landing was handed in before the hand-in carried its tick. The landing says so once, and the session owes the tick, written with `make tick F= T= NOTE=`. The 486 T13 history line says that task's tick was written by `make tick`.
from: ident/why.md (promotion_ticks_nothing and landing_ticks_nothing); ident/CLAUDE.md; ident/history.md

## Q4
answer: No, A is not offered. A `waits=` is met by B's box on develop, or by B's done commit in the handout's start tree. B's tick is only on staging, so the wait stays unmet until the promotion. B is not offered again, because the open boxes the queue offers are still read from staging, where B's box is ticked.
from: ident/why.md (waits_read_develop); ident/CLAUDE.md

## Q5
answer: The revert unticks the task. The box goes back open where the tick took it, in task order. Its archive part is taken out, and its plan section goes back into the open plan. The tick sought is the ejected commit's own, since a hand-in carries its tick. If the tick or block is not found, the task stays ticked, is named `ticked`, and its repair is held open. The files do not say what happens to the `pending` arbiter-fix row itself.
from: ident/why.md (eject_unticks); ident/CLAUDE.md

## Q6
answer: No. The promotion ticks nothing and writes no commit of its own for X. The tick already rode in X's hand-in commit, so develop holds it wherever it holds the work.
from: ident/CLAUDE.md (promotion_ticks_nothing); ident/why.md

## Q7
answer: It established that a task's box ticks when the work reaches develop, not main. The promotion ticked each promoted hand-in's tasks on develop, in a commit of the promotion's own (snapshot/promoted.rs). The authority was the GM's ruling of 2026-12-08. It was an interim ruling, pending the process review he named, and that review reopens it.
from: ident/history.md

## Q8
answer: cannot tell
from: ident/history.md (it does not mention lane-332, the "T38 is already ticked" refusals, or the arbiter's ruling)

## Q9
answer: The promotion's tick was a second writer of the task's state, apart from the work. An ejection reverted the work and left the box ticked. The lane's routes ticked on main, where a landing's tick and the merge of main back left a task's line twice. In 8d1f7e9c28, lane-448's landing archived T472 on main, the merge back kept its open line in tasks/05, and check-2565 refused T472's second line. So the tick, its archive move and a closing tick's feature report were written into the hand-in's one commit.
from: ident/history.md; ident/why.md

## Q10
answer: Once a hand-in ticks on staging, a wait read there would be met before the correctness tier passed the work, earlier than the ruling's moment. So the wait reads develop, so that the promotion meets it. Only the wait's read moves, and the offered boxes stay staging's. 486 T04 had to land first, per plan D11. The files give no further reason for the order. The reason from the files is that once hand-ins carried ticks onto staging, waits read at staging would be met too early.
from: ident/history.md; ident/why.md (waits_read_develop)

## Q11
answer: Renaming would touch 29 files that name the ident (26 before 486's own did) for no reader's gain. So the ident was kept and its text rewritten. The rewrite says the hand-in carries the tick and that the rule of 2026-12-08 stands. The name still says where a task's box ticks, which 486 left as it was.
from: ident/history.md

## Q12
answer: The hand-in carries its own tick, so an untick of later ticks alone would leave the box ticked over reverted work. The eject therefore has to untick a tick inside the ejected commit itself, or one after it. If hand-ins had carried ticks first, an ejection would have reverted the work and left its box ticked. The untick was widened and built first (486 T08, plan D11) so ejections were already safe when hand-ins began to tick.
from: ident/history.md; ident/why.md (eject_unticks)
