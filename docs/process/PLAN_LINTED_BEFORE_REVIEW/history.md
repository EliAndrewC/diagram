# PLAN_LINTED_BEFORE_REVIEW: history

Append-only: one dated entry a change.

## 2026-12-12

Made by feature 483 T42, label `CONVENTION`, for two checks that cited no ident: `make decide`'s lint (385 T84 and T86,
2026-10-19; ported from `plan_lint.py` by 449 T066) and its deferral form (451 T17, D15, 2026-11-20). 481 T16 had sorted the
deferral form's row into `PLAN_REVIEWED_BEFORE_TICK`'s history, where it stays verbatim; 483 T40 and T45 ruled both out of that
decision (`other_holds`), and 483 T42 filed their home. One ident for both, not `SPEC_LINTED_BEFORE_REVIEW` (a spec's lint, the
GM's ruling of 2026-09-12 on specs): the deferral form is one of the lint's findings, refused in the same run, its escape the only
one. Cited by `rust/gate/crates/plan/src/plan/lint.rs` and `lint/deferral.rs`.
