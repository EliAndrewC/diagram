---
kind: adopted
title: the base a hand-in applies a builder's work onto
for: make builder-done's hand-in (l7r-gate land --hand-in) applies the builder's scratch commit onto the base the knob hand-in-base names - origin, origin/main after git fetch origin (the default since 461 T22, phase 2), clone, the HEAD of the coordinator's tree, where the carries run (phase 1; the value keeps the old shape's word), or staged, staging's tip, the commit moving staging by the swap (461 T133, plan D17) - read from docs/settings/switches.json in the coordinator's tree, the layout's switch home (463 D2), by l7r_lane::tiers::hand_in_base (461 T130: no longer the environment variable HAND_IN_BASE, which the hand-in now refuses naming make tiers), for the hand-in, its runner start, the handout's D13 refusal, make builder-trees and the lane's choice of the snapshot batch; set with start-base by make tiers-staged and make tiers-origin (464 T05, 461 plan D24) - a knob set by phase, not measured (461 plan D3, "The base by phase")
measured: 2026-11-27
measurement: none yet - 461 T10 hands in this feature's next task through make builder-done (base clone) and counts the landings refused before a gate over phase 1 against the night of 2026-11-26/27's 19 of 50 (spec, Why)
command: make rust-test CRATE=rust/gate/crates/land_hand_in ONLY="hand_in::tests"
falsifier: in phase 1, a hand-in applied onto the coordinator's tree's HEAD that a later make land in that tree still meets a carry conflict on (the base was not where work lands); from phase 2, one applied onto origin/main that the lane's batch meets a conflict on; at staged, one applied onto staging's tip that the correctness tier's run or the lane's snapshot meets a conflict on, or a hand-in in flight at a switch that does not reach main
threshold: one such conflict a week (it reopens the knob)
cost: for origin, one git fetch a hand-in (none for clone); the knob read once a hand-in, and by the coordinator's Stop rule and make lane-wait (l7r_lane::lane_wake::origin_base, 461 T56 and T64) - from origin, a waiting hand-in no runner serves holds the stop and is said once by the wait, at most one git for-each-ref a Stop and a 5 s poll with no runner
last-audited: 2026-11-27
cadence-days: 30
covers: HAND_IN_BASE
covers: hand-in-base
---

<!-- PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop -->
THE SETTING IS GONE (feature 503's FR-023): from the Rust code with S1776, from the scripts with S2147, its row and its place in the list of
settings with S2158 (all 2026-12-27). Its reason, author and date stand in feature 503's `sorting/settings.md`. What follows is as it was
while the setting stood.

461 T07 (`rust/gate/crates/land_hand_in/src/hand_in.rs`): the hand-in finds its base before it makes the scratch commit, so a
failed fetch refuses with nothing done; any other value of the knob is refused naming both. Weighed in the plan (D3) and not
taken: `origin/main` in phase 1 (it would build on a main without the staged work the tree was handed out on, and D13 would
refuse every handout while a batch stood staged); the lane's tip (work the lane may yet eject).

THE SWITCH (464 T05, 461 plan D24), gone with `start-base` since S1774 (2026-12-27); `make tiers` now refuses this knob's
`origin`. As it was: `make tiers-staged` sets this knob to `staged` first and `start-base` to `develop` after
(the set refuses `develop` beside `origin`), and `make tiers-origin` sets `start-base` back first and this knob last, so a
handout never starts on `develop` while its hand-in would land on `origin/main`. The lane crate's `lane_snapshot/src/run/tests/switch.rs`
holds both ways end to end on a scratch world: two trees in flight and a batch open at the switch, every hand-in on main at the
end. Its finding on the way back, restated in the switch's doc and `make tiers-origin`'s help: at `origin` the lane batches every
hand-in still waiting, a staged one the correctness tier has not run among them, so that one reaches main through the lane's
full gate alone; nothing is lost and nothing waits.
