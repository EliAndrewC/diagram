---
kind: adopted
title: the tier where a task's review is asked
for: the knob review-tier names where a task's plan review runs - builder (each builder writes its plan section, runs make decide and has its review CLEAR before it hands in), staged-to-develop, or develop-to-main (the default: one review batched over the Decisions lists and code of the changes the tier lands, beside lint and coverage) - read by l7r_shared::tiers::review_tier_at for the plan gate, make decide, the tick's plan ask (rust/gate/crates/task/src/tick/refusal.rs), the hand-in and its Decisions list (rust/gate/crates/land/src/land/hand_in.rs, hand_in/decisions.rs) and the brief's STOP POINT (rust/gate/crates/task/src/builder_brief.rs), and by review_tier for the snapshot's ask (rust/gate/crates/lane/src/runner/run/snapshot/review.rs); a record that does not read is builder, the stricter reading (461 T171, T173)
measured: 2026-11-28
measurement: the blocked plan reviews of 461 and 462 over 2026-11-27 and 28, classified from the reviewer's text and the code each forced - 26 task episodes: 12 edge, 3 interface, 2 internal redo, 5 scope only, 4 prose only; a dependent would have changed in 3, a few lines each; of the 17 that changed code the wrong case occurred in 3, was plausible in 8, dormant in 6 (docs/records/measurements/2026-11-28/review-blocks-classified/results.md)
command: make tiers; make rust-test CRATE=rust/guard/shared ONLY="tiers::tests"; make rust-test CRATE=rust/gate/crates/lane ONLY="runner::run::snapshot"
falsifier: the develop-to-main tier's findings log, by class, shows a dependent had to change - an interface others use changed, or the mechanism redone, after a builder built on it at develop - in a larger share of findings than the 3 of 26 the classified baseline found; or the batched review's reds hold main longer than the builders' reviews cost (123 s a pass's median, 266 s its 90th percentile over 2,017 plan-review rows, read 2026-11-27, in the reviewer's context)
threshold: a dependent changed in more than 1 finding in 5 over the first twenty findings (GUESS; it reopens the knob, staged-to-develop the setting to try)
cost: at develop-to-main, one plan-review dispatch a batch over every change's Decisions list, and a finding fixed by the batch's fix-up builder; at builder, a plan section, make decide and a review round each task
last-audited: never
cadence-days: 30
covers: review-tier
covers: REVIEW_TIER
---

The rulings behind it, the GM's words (`specs/461-landing-lane/request.md`, 2026-11-28, late evening):

- "just as we have taken away lengthy checks like our landing gates and linting from the builders that the task review maybe gets
  taken away from the builders as well. and that also gets batched as part of having something go from the develop branch into
  main. Does that sound right to you? because we can measure what effect that kind of thing has on landing code and whether we are
  catching errors too late in the process in the way that in practice interferes with other things."
- "I don't have a really strong feeling about whether this should land in the staging to develop phase versus the develop to main
  phase. though that does actually seem like a setting that should be tunable and something that the process reviewer should be
  able to look at."
- "I think that number of code changes is the wrong metric unless we are classifying those code changes" - so the falsifier counts
  findings by class, never a bare count.
- "Given that set of findings, then I agree that develop to main is the correct place to put this because, as you say, the number
  of defects which ended up landing on develop was relatively low, and the cost of preventing them would be disproportionately
  high."

Weighed: `staged-to-develop` (each finding met before develop and so before a builder starts on it, at the cost of a review on the
tier that "really needs to be fast"); `builder` (the process before the amendment, kept as the stricter reading of a record that
does not read).
