---
kind: adopted
title: the silent builder - the runner ends a builder whose transcript stands silent past a bound and briefs its work again
for: a builder hung on a dropped connection (a laptop sleep, a network outage) no longer holds a tree and a run-list slot for hours; the lane's stall line names it
measured: unmeasured
first-audit: the lane's log over a week of runner dispatches - each silent end, whether its builder was truly hung (no transcript write, no live child) or only between calls, and the minutes each hang held a tree before it
measurement: none yet of the knobs. Derived from the harness and guards: a foreground call moves to the background at 180 s, and a guard-held make runs at most 600 s (builder_confine_hooks/background.rs), so a working builder is never silent past 600 s outside a make; on 2026-12-14 three builders hung 5+ hours after a laptop sleep (477 T515's filing)
command: make rust-test CRATE=rust/guard/shared/lane ONLY="lane_wake"; make rust-test CRATE=rust/gate/crates/lane_dispatch ONLY="dispatch::silent"
falsifier: a silent end of a builder that was working (its transcript written within the next minute, or a live child process), more than once in a week (raise the bound); or a hung builder held a tree past an hour (lower it)
threshold: either, once in a week of runner dispatches (GUESS)
cost: at each runner poll, one stat of each live builder's transcript and one process walk of its tree
last-audited: never
cadence-days: 14
covers: SILENT_S
covers: MAKING_S
covers: HANDING_IN_S
---
<!-- PROCESS: LANE_AGENT_ENDED_BY_RUNNER.silent_ended -->
477 T515 (handed in by hand under the round arbiter's ask:t515-hand-in). SILENT_S (600 s) is a builder's longest quiet at work
outside a make; MAKING_S adds a guard-held make's 600 s while one runs under it; HANDING_IN_S (1,800 s) bounds a hand-in, whose
apply, first pass and commit write no transcript, at three times a guard-held make. All three are GUESS knobs: no measurement
set them, and this entry's falsifier is what would move them.
