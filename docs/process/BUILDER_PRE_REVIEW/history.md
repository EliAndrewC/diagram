# BUILDER_PRE_REVIEW: history

Append-only: one dated entry a change.

## 2026-12-09

Made by feature 477 T290, the GM's proposal of 2026-12-09 (`specs/477-lane-builder-followups/request.md`, the paragraph beginning
"But do you know what I mean about that"), label `GUESS`. The knob `review-tier` set from `develop-to-main` (its default, unset in
`docs/settings/switches.json` until now) to `builder`, taking effect when this change reaches the coordinator's tree. Its baseline
the five figures of 477 T289 (`measurements.jsonl`, line 1: measured at `develop-to-main`, before the switch, so no value's
`measurement`); triggers at 2 days or 25 landings (part 3, 477 T304) and 7 days or 100 (part 4, 477 T305), each waiting on the
session; self-assessment the checklist `self-assessment.md`. Cited by `rust/guard/shared/src/tiers.rs` at `REVIEW_TIER`.

## 2026-12-10

Feature 477 T343, the GM's words of 2026-12-10 (`specs/477-lane-builder-followups/request.md`): figure (1) read by the kind of
change as well as overall. Five kinds crossed with two domains, a tag `make task-add KIND=` writes, each kind's expected follow-ups
a landed change a `GUESS` at `rust/gate/crates/core/src/change_kind.rs` `KINDS` (`decision.md`, "Follow-ups by the kind of
change"); `make pre-review-figures` prints the rows by kind. The knob `review-tier` unchanged.

## 2026-12-10 (477 T348)

The kinds and the tag's reader moved from `rust/gate/crates/core/src/change_kind.rs` to `rust/guard/shared/src/change_kind.rs`
(the gate's core re-exports them) so the pool's run list reads each kind's follow limits; the expected rates unchanged.
