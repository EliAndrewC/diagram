---
kind: adopted
title: where a builder's tree starts - origin/main or develop's tip
for: make builder-tree hands a tree out at the commit the knob start-base names - origin, the clone's HEAD held equal to origin/main (the default, D13), or develop, develop's tip, the hand-ins the correctness tier has run green (461 T134, plan D18) - read from the clone's docs/settings/switches.json by l7r_lane::tiers::start_base; set to develop only beside hand-in-base staged (the set's clash rule), and both together by make tiers-staged and make tiers-origin (464 T05, 461 plan D24)
measured: 2026-11-29
measurement: none yet - a setting by phase, not a measured value; the switch's two end-to-end tests (2026-11-29) hold that a tree handed out at origin before a switch hands in onto the base the record names after it, one handed out at develop onto staging whatever the record names (its registry start, 461 plan D18 and D24's row), and each reaches main
command: make rust-test CRATE=rust/gate/crates/lane_batch ONLY="run::tests::switch"; make rust-test CRATE=rust/gate/crates/lane_tier ONLY="tiers::switch"; make rust-test CRATE=rust/gate/crates/task ONLY="builder_tree"
falsifier: at develop, a builder's hand-in onto staging that conflicts with work develop's tip did not yet hold more often than one at origin conflicted with main (the base is behind where work lands); or a handout at develop that waits on the correctness tier's run
threshold: one such conflict among the last 100 landed tasks (both GUESSES; it reopens the knob)
cost: none at origin; at develop, one rev-parse of develop a handout, and a tree that starts without the hand-ins still on staging
last-audited: never
cadence-days: 30
covers: start-base
covers: tiers-staged
covers: tiers-origin
---

<!-- PROCESS: WORK_COMPARED_WITH_DEVELOP.starts_at_develop -->
461 T134 (`rust/gate/crates/task_tree/src/builder_tree/env.rs`) reads the knob where a tree is handed out. `develop` and not
`staging`: `develop` holds only what the correctness tier ran green, so a tree never starts on a change the tier may yet eject
(plan D18); weighed and not taken, `staging`'s tip (fresher, but a red there would sit under every tree handed out after it).
`origin` stays a value for the way back. The switch (`rust/gate/crates/lane_tier/src/tiers/switch.rs`, 464 T05) moves this knob
second on the way to `staged` and first on the way back, so neither order leaves a handout on `develop` with its hand-in bound
for `origin/main`; it is refused, nothing written, unless both branches hold `origin/main`, the correctness tier's tree is in the
pool and both runners can start, every ground that does not stand named with its fix at once.
