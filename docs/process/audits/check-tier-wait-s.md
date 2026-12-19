---
kind: adopted
title: the seconds the correctness tier waits before its snapshot
for: once staging has moved, the correctness tier waits the knob check-tier-wait-s's seconds before it takes its snapshot of staging, so hand-ins arriving close together are checked in one run - the default 0, a snapshot at once - read from the clone's docs/settings/switches.json by l7r_lane::tiers::seconds before each step of the tier's runner (rust/gate/crates/lane_runner/src/runner/check.rs, knobs); set by make tiers SET=check-tier-wait-s=<seconds> REASON=
measured: unmeasured
first-audit: over the first fifty correctness-tier runs under the staged setting, the hand-ins each snapshot held, and how many runs began while another hand-in reached staging within the run's own length (each a run a wait of that length would have folded into the next)
measurement: none yet - a GUESS set at 0 by 461 T130 (plan D19's table), so nothing waits until a measurement says a wait pays
command: make tiers; make rust-test CRATE=rust/guard/shared/lane ONLY="tiers::tests"; make rust-test CRATE=rust/gate/crates/lane_runner ONLY="runner::check"
falsifier: at 0, more than a third of the tier's runs followed within one run's length by another hand-in that waited a whole run for its own (a wait would have batched them for less than it cost); at any wait above 0, a builder's handout at develop held for the wait with no second hand-in arriving in it
threshold: a third of fifty runs (GUESS; it reopens the knob)
cost: at 0 none; at a wait w, up to w seconds added to every hand-in's way to develop, against one run saved for each hand-in folded in
last-audited: never
cadence-days: 30
covers: check-tier-wait-s
covers: CHECK_TIER_WAIT_S
---

No words of the GM's set the value. The ruling it serves, his words (`specs/461-landing-lane/request.md`, 2026-11-28, evening), `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): option 3, as three branches" - so the wait starts at none, and a measurement,
not a guess, moves it. Its twin at the landing tier, `land-tier-wait-s` (the lane's `LANE_WAIT_S`), has its entry in
`docs/process/audits/lane-batch-cap.md`.
