# TASK_TICK_BRANCH: history

Append-only: one dated entry a change.

## 2026-12-08

Made by feature 477 T198, label `RULED`: the GM's interim ruling of 2026-12-08 (`specs/477-lane-builder-followups/request.md`,
"2026-12-08 - a task's box ticks when it reaches develop"), pending the process review he named, as all idents await. No existing
ident covered which branch a tick happens on, so nothing was reversed. The tick moved from the develop-to-main batch's landing
(`land/ticks.rs`) to the correctness tier's promotion (`snapshot/promoted.rs`). Until this landed, the session ticked promoted
tasks by hand.

## 2026-12-14

Rewritten by feature 486 T14 (plan D10), label still `RULED`: the GM's rule of 2026-12-08 stands (a task is done when its work
reaches `develop`), and the mechanism 477 T198 built for it is replaced. Under 477 T198 the correctness tier's promotion ticked
each promoted hand-in's tasks on `develop` in a commit of its own (`snapshot/promoted.rs`, an `owed` line `promotion-tick` for a
tick refused), and `waits=` read boxes at `staging`. That tick was a second writer of the task's state, apart from the work it
recorded: an ejection's revert reverted the work and left the box ticked, and the lane's other routes ticked on main, where a
merge back conflicted with the archive (lane-448's T472, check-2565, 2026-12-13). The GM approved the fix on 2026-12-13
(`specs/486-one-writer-one-home/request.md`): "A builder's commit that lands its work should include landing the tick that
indicates the work was done". Since 486 T05 to T08 the hand-in ticks its tasks inside its own commit, `make tick` files onto
`staging`, promotion and landing tick nothing, `waits=` reads the box on `develop` and an ejection reverts the tick with the work.
The ident was kept, not renamed (plan D10): 29 files name it, and a rename would touch each for no reader's gain.
