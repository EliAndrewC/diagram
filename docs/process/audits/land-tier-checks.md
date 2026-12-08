---
kind: adopted
title: the landing tier's checks - the gate and the push checks whole
for: the develop-to-main tier lands a batch only through the gate and the push checks whole, as every landing did before the tiers (461 FR-008) - the one value of the knob land-tier-checks, full, moved only on the GM's words; that tier is where every hook suite, the dependents' tests, coverage, lint and format, the file-length and record checks, the audit entries, the guard-message check and the batched task review run (464 spec, "What runs at develop-to-main")
measured: 2026-11-29
measurement: none of its own - a standard kept, not a measured value; read 2026-11-29 (grep of rust/, scripts/ and the Makefile for land-tier-checks and LAND_TIER_CHECKS): no reader branches on the knob, since it takes the one value full and the lane's gate runs the full route whatever it holds; a second value would need a reader as well as the GM's words. Since 468 T203 (the GM 2026-12-05, "Validation re-runs only what the fix-up touched") it takes fixup-partial too, read by the lane (`l7r_shared::tiers::fixup_partial`, `runner/run/fixup/across.rs`): the attempt after a batch's fix-up, over the same main, keeps every check its commit does not reach (scope reach); the time saved is unmeasured - its first fix-up batches (468 T205, 2026-12-05, docs/records/measurements/2026-12-05/468-t205-partial-rerun/results.md) were too few and none exercised the reach rule (a commit reaching everything; two kept by the class table through the first-red read, 468 T222), measured again under 468 T223
command: make tiers; make rust-test CRATE=rust/guard/shared ONLY="tiers::tests"
falsifier: a check the gate or the push held before the tiers that a develop-to-main landing skipped (FR-008 broken); or the tier's batches so long, the full checks whole, that develop's hand-ins wait on main past a day and the process reviewer's figures name the checks as the cause
threshold: one skipped check (it is a defect), or a week in which main fell a day behind develop twice (GUESS; it reopens the question, for the GM)
cost: the whole gate and the push checks a batch, 3 to 15 minutes a gate as the session estimated it (a GUESS from nine lane gates, 2026-11-28 evening), one run for every hand-in the batch holds
last-audited: never
cadence-days: 30
covers: land-tier-checks
covers: LAND_TIER_CHECKS
---

The rulings behind it, the GM's words (`specs/461-landing-lane/request.md`):

- 2026-11-28 (evening), on why standards are checked here and not before develop: "it is perfectly legitimate to have that be a
  thing that we gate on because code coverage is important. However, I don't think that having some uncovered code should
  necessarily be a thing that blocks us from using what has already been completed in a previous task in order to perform a
  follow-up task. because that is not an issue with the correctness of what we are doing. That is an issue with our project
  standards not being fully met."
- 2026-11-28 (evening), the three branches: "a lengthier landing process  are needed based on the full set of integration and
  correctness checks before things make their way all the way to main."
- 2026-11-29, the dependents' tests: "for now doing it at the develop to main level seems sensible to me unless you have data
  indicating otherwise."

461 FR-008 ("Nothing of the existing checks is dropped: a change lands only through the same gate and push checks as today") is
the spec's, not his words. What each check's place at this tier rests on is listed, with whose words put it there, in
`specs/464-develop-to-main-tier/spec.md` ("What runs at develop-to-main, and whose words put it there").

- 2026-12-05, `fixup-partial` (468 T203; `docs/process/process-decisions.md`, "Validation re-runs only what the fix-up touched"): "I feel
  like the rerun gate should be partial, right? ... go ahead and make that change to make reruns partial". Nothing is dropped: the
  first attempt ran every check over the batch; the attempt after the fix-up runs the crates its commit touches and those built
  on them, and the guard suites its paths select, the rest standing on the red attempt's green and none kept green for the fixed
  code, so the next landing's gate runs them again. What `full`'s class table keeps it keeps too, at the class's own scope (review
  f261 of batch lane-214): a lint or format fix-up's tests, coverage and guard suites everywhere, as the GM's 2026-12-01 words have
  it, so the value only ever keeps more. A main moved meanwhile, a halving's set or a cut keeps nothing. The default
  stays `full`, the rule before the value; the session sets `fixup-partial` (`make tiers SET=land-tier-checks=fixup-partial`).
