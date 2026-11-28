---
kind: adopted
title: a red batch's fix-up, and the bound on its wait
for: a batch whose gate is red only in what one pass fixes - lines no test reaches, a lint, a format - ejects nothing: one fix-up builder works on top of the whole batch, the batch is gated once more and lands whole (461 T120; US4, FR-004 as amended 2026-11-28); and make lane-wait says once a batch that has awaited its fix-up's commit for FIXUP_STALL_S (3 hours, LANE_FIXUP_STALL_S), its runner alive or ended
measured: unmeasured
first-audit: the first ten batches that ask a fix-up - for each, the gate runs and the minutes from its fixup line to its landed line, beside what the same reds cost before it (one repair builder and one further gate a placed change); and the minutes from each fixup line to the next carry line, the fix-up builder's own time, which sets the bound
measurement: none of the fix-up itself: no fix-up builder has run. What it answers, measured 2026-11-28 from l7r-lane/lane.jsonl: 29 gate runs had landed 15 changes, each placed red ejecting its change to a repair builder and a further gate of its own (the session's count, in specs/461-landing-lane/request.md); batch 461-6's one coverage gap ejected its change as repair r12
command: make rust-test CRATE=rust/gate/crates/lane ONLY="fixup awaiting one_pass"
falsifier: batches that ask a fix-up landing in more gate runs, or more minutes, than the ejections they replace; or an awaiting line written for a batch whose fix-up builder was at work and inside its usual time
threshold: more runs or minutes over the first ten such batches (GUESS); one awaiting line for a builder at work (it reopens the knob)
cost: one more gate a batch red in both kinds (the other kind's change ejected first); the wait reads the lane's log each 5 s poll whether or not the runner lives (it read it only for a live runner before)
last-audited: never
cadence-days: 30
covers: FIXUP_STALL_S
covers: landing refusal land/cheap.rs #8
covers: landing refusal land/cheap.rs #9
---

461 T120's build half (`rust/gate/crates/lane/src/runner/run/fixup.rs`, `rust/gate/crates/lane/src/wake.rs`,
`rust/guard/shared/src/lane_log.rs`). The GM, 2026-11-28: "I would have expected that we'd be doing something like "6 tasks landed,
so let's fix all the coverage issues allat once"."

FIXUP_STALL_S is a GUESS chosen by the task's builder with nothing behind it: a batch awaiting its fix-up is waiting, not stalled,
so the 45-minute stall bound (`dev/audits/test-run-ceiling.md`) and the dead runner's line never fire on it, and this longer bound
is the one word the lane says if the commit never comes - the fix-up's wake may be the last line it writes, and every later
hand-in waits behind the open batch. None was weighed and declined: a builder never briefed would leave the lane silent for good.
Three hours is to be replaced by a figure from the first fix-up builders' own times.

Weighed and not built here: a second fix-up for a batch whose first did not close every gap (one a batch: a red the fix-up's own
gate shows again is ejected by the rules before it, US4); a fix-up asked inside a halving; a fix-up for a red of both kinds that
one line places on several changes (halved as before).
