# BUILDER_STOPS_READY_TO_LAND: history

Append-only: one dated entry a change.

## 2026-12-12

Made by feature 483 T42, label `CONVENTION`, for a hold that cited no ident: the not-ready hold (451 T84, 2026-11-21; quiet past
review-tier `builder` since 464 T117, 2026-11-30) and the background hold (464 T83, 2026-11-29), one guard,
`rust/guard/src/guards/builder_stop_hooks.rs`. 481 T16 had sorted the guard's row of the root `CLAUDE.md`'s old guard table into
`PLAN_REVIEWED_BEFORE_TICK`'s and `LIVE_RUN_NOT_ABANDONED`'s histories, where it stays verbatim; 483 T40 ruled it out of
`PLAN_REVIEWED_BEFORE_TICK` (`other_holds`) and filed its home as 483 T42. Its own ident, not `LIVE_RUN_NOT_ABANDONED` (a
session's turn ended on a detached `make` that nothing will report) nor `BUILDER_PRE_REVIEW` (the review tier's setting, which
the not-ready hold reads): the two holds are one rule, that a dispatched builder stops with its work finished, and they share
the guard's builder test, context-cap exit and recording. Cited by `builder_stop_hooks.rs` and `builder_stop_hooks/background.rs`.

## 2026-12-19

489 T78: the background hold widened from a builder the session dispatched to every agent, its refusal naming the kill of a run that
will never end beside the wait. A measure-reader had ended on 2026-12-18 with a hung `find` of its own running, seen by the GM an hour
and a half later.
