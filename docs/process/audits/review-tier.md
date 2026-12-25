---
kind: adopted
title: the tier where a task's review is asked
for: the knob review-tier names where a task's plan review runs - builder (each builder writes its plan section, runs make decide and has its review CLEAR before it hands in), staged-to-develop (the correctness tier reviews each snapshot before it moves develop, its findings ejected: the lane's snapshot/review.rs, 483 T55) or develop-to-main (the default: one review batched over the Decisions lists and code of the changes the tier lands, beside lint and coverage) - read by l7r_lane::tiers::review_tier_at for the plan gate, make decide, the tick's plan ask (rust/gate/crates/task_tick/src/tick/refusal.rs), the hand-in and its Decisions list (rust/gate/crates/land_hand_in/src/hand_in.rs, hand_in/decisions.rs) and the brief's STOP POINT (rust/gate/crates/task_brief/src/builder_brief.rs), and by review_tier for the snapshot's ask (rust/gate/crates/lane_snapshot/src/run/snapshot/review.rs); a record that does not read is builder, the stricter reading (461 T171, T173); staged-to-develop was refused by 483 T51 while no tier asked its review, and taken again once 483 T55 wired it
measured: 2026-11-28
measurement: the blocked plan reviews of 461 and 462 over 2026-11-27 and 28, classified from the reviewer's text and the code each forced - 26 task episodes: 12 edge, 3 interface, 2 internal redo, 5 scope only, 4 prose only; a dependent would have changed in 3, a few lines each; of the 17 that changed code the wrong case occurred in 3, was plausible in 8, dormant in 6 (docs/process/BUILDER_PRE_REVIEW/measurements/2026-11-28/review-blocks-classified/results.md)
command: make tiers; make rust-test CRATE=rust/guard/shared/lane_facts ONLY="knobs::tests"; make rust-test CRATE=rust/gate/crates/lane_batch ONLY="run::snapshot"; make rust-test CRATE=rust/gate/crates/lane_tier ONLY="snapshot::tests::review"
falsifier: the develop-to-main tier's findings log, by class, shows a dependent had to change - an interface others use changed, or the mechanism redone, after a builder built on it at develop - in a larger share of findings than the 3 of 26 the classified baseline found; or the batched review's reds hold main longer than the builders' reviews cost (123 s a pass's median, 266 s its 90th percentile over 2,017 plan-review rows, read 2026-11-27, in the reviewer's context)
threshold: a dependent changed in more than 1 finding in 5 over the first twenty findings (GUESS; it reopens the knob, staged-to-develop the setting to try, its review wired by 483 T55)
cost: at develop-to-main, one plan-review dispatch a batch over every change's Decisions list, and a finding fixed by the batch's fix-up builder; at builder, a plan section, make decide and a review round each task
last-audited: never
cadence-days: 30
covers: review-tier
covers: REVIEW_TIER
---

The rulings behind it, the GM's words (`specs/461-landing-lane/request.md`, 2026-11-28, late evening):

- that the task review leave the builders as the landing gates and lint did, batched into the develop-to-main promotion, measured for its effect on landing code and on errors caught late (`specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (late evening): the task review leaves the builder too - batched at the develop-to-main tier; the normal process, not a third route")
- that which tier the review belongs to is a setting, and a count of code changes is the wrong metric unless the changes are
  classified (`specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (late evening): which tier the review belongs to is a
  setting; a count of code changes is the wrong metric unless they are classified") - so the falsifier counts findings by class,
  never a bare count.
- that develop-to-main is the place, since few defects reached develop and preventing them earlier would cost far more
  (`specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (late evening): the task review at develop-to-main, decided on the
  classified findings").

Weighed: `staged-to-develop` (each finding met before develop and so before a builder starts on it, at the cost of a review on the
tier that "really needs to be fast"); `builder` (the process before the amendment, kept as the stricter reading of a record that
does not read).

The builder pre-review trial's baseline (477 T289, 2026-12-09, the GM's proposal in `specs/477-lane-builder-followups/request.md`,
"The GM, 2026-12-09 ~11:0Z"): its five figures at `develop-to-main`, over the 168 h to 2026-12-09T13:30Z and the last 60 changes
landed on main - 0.62 follow-up tasks filed a landed change (0.46 builder-filed boxes, 0.15 findings carried), 0.28 tier-review
findings a landed change (0.320 a reviewed change; dependent 17 of 281), 4.53 changes reaching main an hour, and a task's builders
a median 10.6 min wall and 3.23 M tokens - with the command that reruns them unchanged at each check-in
(`docs/process/BUILDER_PRE_REVIEW/measurements/2026-12-09/477-t289-builder-pre-review-baseline/`). 477 T290 switches the knob to `builder`
after it, a trial whose decision, triggers and self-assessment are `docs/process/BUILDER_PRE_REVIEW/` (its check-ins at 2 days or 25 landed
tasks and at 7 days or 100).

The audit by kind of task (489 T82, 2026-12-18, the GM's question of that day, `specs/489-lane-builder-followups-2/request.md`,
"the task reviews - what they cost, what they catch, by kind of task"), 596 landed tasks since 2026-12-08. The plan review blocked
80 of 631 passes, and 45 of the 60 blocks that could be followed led to a source change or a filed task, at 1.31 M tokens each;
structural tasks were blocked 40% of the time, mechanism 22%, docs 10%, local 9%. Where no code landed, 4 blocks in 73 passes changed
text alone. The batch review has not run since the knob went to `builder`; in its last two days it stopped 10 of 60 findings before
main. No setting is changed here: the levers are filed as 489 T88, T89 (held for the GM's decision) and T90
(`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t82-task-reviews/results.md`).

The reviews asked again after a CLEAR (489 T90, 2026-12-18), 32 passes, all CLEAR: 5 were for a removed `make task-add` stub alone,
and `make plan-delta` and the tick now owe none for it. The other 27 changed what a section says or were asked beside the first
review, so no further change is cleared by a tool
(`docs/process/PLAN_REVIEWED_BEFORE_TICK/measurements/2026-12-18/489-t90-reviews-after-clear/results.md`).

The filing checklist (489 T89, 2026-12-18, the GM's yes to T82's answer): a measurement task, and a task landing no code, answers four
questions in its plan section in place of the plan review, the first three asked by `make task-add` as it is filed. Decided on T82's 73 passes over such tasks: 9.5 M tokens and 1.68 h for 4
blocks, each answered in text (`docs/process/PLAN_REVIEWED_BEFORE_TICK/`, its `blocks_judged`).

What a builder leaves undone without saying (489 T92, 2026-12-18), over 40 of the 424 code tasks landed since the batch review went
off: 5 of 40 tasks (95% interval 5.5 to 26.1%) and 8 of 112 parts were left out with the report and the commit silent. The plan
section or a test file explained 7 of the 8, the plan review had named 6, and the one cost found was a duplicate task. Adopted: one
`NOT BUILT` line in the report format, filed as 494 T42. A gate at the hand-in was left until that line had run, and refused on
the recount (499 T63, 2026-12-25: 2 of 40 tasks silent; `docs/process/BUILDER_REPORT_FIXED_FORMAT/history.md`). The batch
review stays off, as the GM settled on 2026-12-18 (`docs/records/measurements/2026-12-18/489-t92-left-undone/results.md`).

Whether the plan review is worth its cost (494 T14, 2026-12-25, the GM's question of 2026-12-17: a small tweak, or ripping the plan
reviewer out). Kept at `builder`, for every kind of task. Of 1,533 reviews since 2026-12-12, 212 (14%) blocked, and 102 of the 180 that could
be followed led to a source edit before the next review. The reviews take 2.3% of the builders' time and 1.5% of their tokens. Of 40 blocks
read by hand, 30 were for a part of the task left out, none for wording, and a later check might have caught 1. Declined on these figures:
dropping the review, dropping it for docs, local or speed tasks (80 of the 212 blocks), dropping second reviews (32 of them), and turning
the batch review back on. Filed: S131 and S132. What the review misses was not measured, and the trial's own check-ins, 492 T07 and T08, are
overdue (`docs/records/measurements/2026-12-25/494-t14-review-worth/results.md`).
