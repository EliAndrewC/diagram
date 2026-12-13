# PLAN_LINTED_BEFORE_REVIEW: a plan section does not spend a review round on what a script can find

## The decision

What a script can find in a task's plan section is found by `make decide` before the section's plan review is dispatched, and
again by `make plan-delta`, every finding in one run: a quotation attributed to the GM that the feature's `request.md` does not
hold, a figure with no label (a measurement's word, date and method, or an `m:` key), a red exit missing, and a found-and-left
deferral without its form. The plan review then rules on substance alone. It is the plan's counterpart of
`SPEC_LINTED_BEFORE_REVIEW`, which holds a spec to the same rule.

| check | what it refuses | where | escape |
|---|---|---|---|
| the lint (feature 385 T84 and T86, 2026-10-19; ported by 449 T066) | a GM quote not in `request.md`, an unlabeled figure, a missing red exit and the other findings `lint.rs` names, all in one refusal | `rust/gate/crates/plan/src/plan/lint.rs` | none |
| the deferral form (feature 451 T17, D15, 2026-11-20) | a `**Found and left?**` item that defers a defect without why it is not fixed here, the task it is filed as and the open task it lands before, or a fix of a class of defect without how every instance was found | `rust/gate/crates/plan/src/plan/lint/deferral.rs` | `DEFER_FORM_OK="<reason>"` on the command, recorded under `plan-gate` |

`BUILDER_STOPS_READY_TO_LAND`'s not-ready hold reads the deferral form through `l7r-gate plan decided`. It is not
`PLAN_REVIEWED_BEFORE_TICK`'s: `PLAN_REVIEWED_BEFORE_TICK.other_holds` rules `make decide`'s lint out of that decision, which
holds the tick and the push on the review's verdict (483 T40, T45).

## Its motivation

The lint: the evening of 2026-10-18 sent 42 plan reviews, and four came back unreviewable for what a script can see first
(385 T84). The deferral form: two of the window's first-round plan-review blocks were deferrals with no order (451's spec, User
Story 5; 451 T17).

Its label is `CONVENTION`: no figure stands behind its rules. Its escape's use is counted: `make guard-log GUARD=plan-gate`
logged 36 `defer-form-ok` escapes since 2026-11-28, read 2026-12-12
(`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/results/2026-12-12T14-42-17Z/`, 483 T40's run of that decision, which
named them as not its own).

## Its enforcement and self-assessment

Enforced by `make decide` and `make plan-delta`, whose code cites this ident. Its self-assessment is its escapes' and refusals'
count, recorded by FR-013's route (481 plan D21) when it is first measured; no checklist yet.
