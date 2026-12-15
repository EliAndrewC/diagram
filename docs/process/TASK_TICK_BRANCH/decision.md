# TASK_TICK_BRANCH: the branch on which a task's box is ticked

## The decision

A task's box is ticked by the hand-in that carries its work. The tick rides in that hand-in's one commit onto `staging`, so it
reaches `develop` with the work and is done, as the builder queue's `waits=` asks, once it is on `develop`. The correctness tier's
promotion (`staging` to `develop`) and the develop-to-main batch's landing tick nothing. Since feature 486 (T05 to T07, plan D10),
this has replaced the mechanism 477 T198 built, in which the promotion wrote the tick on `develop` in a commit of its own; that
history is in `history.md`.

The rule the GM set stands: a task counts as done when its work reaches `develop`, not main. The GM, 2026-12-08, an interim ruling
until the process review he named. His words are recorded in `specs/477-lane-builder-followups/request.md`, section "2026-12-08 - a
task's box ticks when it reaches develop":

> And I think the decision should probably be that we do indeed tick off tasks as they reach develop, rather than when they reach
> main. And that way, you can continue on in that way while I go to work.

Feature 486 changed who writes the tick, not when a task counts as done. The GM, 2026-12-13 (`specs/486-one-writer-one-home/request.md`,
"The GM's words, 2026-12-13"):

> A builder's commit that lands its work should include landing the tick that indicates the work was done.

His question first ("if we're branching off of develop, then shouldn't it tick when it reaches develop?") asked whether an existing
decision with its own ident covered this. None did. A search of every `docs/process/*/decision.md` for "tick" on 2026-12-08 found
idents about what a tick checks (`PLAN_REVIEWED_BEFORE_TICK`, `FEATURE_CLOSES_WITH_REPORT`, `LANDING_TAKES_FINISHED_WORK`), but
none about which branch it happens on.

## What carries it out (486 T03 to T08)

| rule | mechanism |
|---|---|
| **a hand-in ticks the tasks it completes inside its own commit**: its own tasks (`Completes:` / `Leaves open:`) and those it builds inside it (`Built here:`, `ALSO=`). The tick is `make tick`'s (`l7r_gate_task::tick::tick`), so every check it runs runs at the hand-in: the plan review, the closing check and its feature report, a pending round-arbiter fix settled, `Completes:` / `Leaves open:`. A refused tick refuses the hand-in, nothing committed (486 T05, T15) | [`rust/gate/crates/land/src/land/hand_in/own_tick.rs`](../../../rust/gate/crates/land/src/land/hand_in/own_tick.rs) |
| **a tick with no hand-in** (a session's own task, a research box): `make tick` commits the tick and its archive move and files them onto `staging` by the normal filing route, never onto main or `develop`; it is refused in a pool tree (486 T03) | [`rust/gate/crates/land/src/land/file_staged/tick.rs`](../../../rust/gate/crates/land/src/land/file_staged/tick.rs) |
| **the promotion ticks nothing**: it writes one `promoted` line, `id` and `develop`, and no commit of its own. The direct route, the lane's tick of a hand-in main reached by another route and the owed tick, all of which ticked on main, were removed with it (486 T06) | [`rust/gate/crates/lane/src/snapshot/promoted.rs`](../../../rust/gate/crates/lane/src/snapshot/promoted.rs) |
| **a landing ticks nothing**, lane or hand: a box still open is said once, its tick owed to `make tick` (486 T07) | [`rust/gate/crates/land/src/land/ticks.rs`](../../../rust/gate/crates/land/src/land/ticks.rs) |
| **a `waits=` is met by the task's box on `develop`**: a box ticked on `staging` alone (handed in, not yet promoted) meets no wait, so a wait is met at the same moment as under 477 T198 (486 T04) | `rust/guard/shared/src/builder_queue/facts.rs` |
| **an ejection reverts the tick with the work**: the ejected hand-in's own tick and archive move are undone in its revert, so the box is open again (486 T08) | [`rust/gate/crates/land/src/land/eject_revert/untick.rs`](../../../rust/gate/crates/land/src/land/eject_revert/untick.rs) |
