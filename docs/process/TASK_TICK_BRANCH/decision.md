# TASK_TICK_BRANCH: the branch on which a task's box is ticked

## The decision

A task's box is ticked when its work reaches `develop`, not when it reaches main. The correctness tier's promotion (`staging` to
`develop`) ticks each promoted hand-in's tasks on `develop`'s new tip, with the tick `make land` used to make. The develop-to-main
batch's landing ticks nothing. The GM, 2026-12-08, an interim ruling until the process review he named. His words are recorded in
`specs/477-lane-builder-followups/request.md`, section "2026-12-08 - a task's box ticks when it reaches develop":

> And I think the decision should probably be that we do indeed tick off tasks as they reach develop, rather than when they reach
> main. And that way, you can continue on in that way while I go to work.

His question first ("if we're branching off of develop, then shouldn't it tick when it reaches develop?") asked whether an existing
decision with its own ident covered this. None did. A search of every `docs/process/*/decision.md` for "tick" on 2026-12-08 found
idents about what a tick checks (`PLAN_REVIEWED_BEFORE_TICK`, `FEATURE_CLOSES_WITH_REPORT`, `LANDING_TAKES_FINISHED_WORK`), but
none about which branch it happens on. Before this ruling, the tick on main had been the landing's tick, kept from the time when
there was one branch (405 T51) and carried over when the three tiers came in (461).

## What carries it out (477 T198)

| rule | mechanism |
|---|---|
| **a promotion ticks the hand-ins it moved onto `develop`** - each hand-in of the move's first-parent chain (minus the superseded, the ejected and those `origin/main` already holds), with the tasks its message builds inside it (`Built here:`, `ALSO=`) beside its own. The tick is `make land`'s (`l7r_gate_task::tick::tick`, `--landing`), so every check it runs still runs: the plan review, the closing check and its feature report, a pending round-arbiter fix settled, and `Completes:` / `Leaves open:`. The ticks go in ONE commit carried onto `develop` under `staging`, as a spec-only filing is. The done refs are kept for the batch. One `promoted` line is written, and a tick that does not go gets one `owed` line `promotion-tick` naming `make tick` | [`rust/gate/crates/lane/src/snapshot/promoted.rs`](../../../rust/gate/crates/lane/src/snapshot/promoted.rs), called at each green move (`snapshot.rs`, `snapshot/red.rs`); `snapshot/tests/promoted.rs` |
| **a lane batch's landing ticks nothing**: its boxes were ticked at promotion, and the batch carries those ticks to main. A box still open there is said once and left to the session | [`rust/gate/crates/land/src/land/ticks.rs`](../../../rust/gate/crates/land/src/land/ticks.rs) `lane_untick` |
| **a `waits=` is met by `develop`'s box**: the queue reads ticked boxes at `staging`, and `staging` holds `develop` and so its ticks | `rust/guard/shared/src/builder_queue/facts.rs` (unchanged) |

What stays as it was: the direct route (461 T233) still ticks its blocking hand-ins on main in the same step, since main took them
then, and the promotion's tick skips them. The lane's ticks of a hand-in main reached by another route (461 T235) and of a task
owed its tick (477 T24) are also unchanged. Both skip a task whose box `staging` already ticks, and the promotion's tick puts its
box there.
