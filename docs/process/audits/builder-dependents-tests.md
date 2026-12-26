---
kind: adopted
title: a builder runs no test of a crate it did not change
for: a test of a crate built on a changed one runs once for a batch, at the develop-to-main gate, not in each builder's every check
measured: 2026-12-23
measurement: docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t03-dependents-tests/results.md
command: python3 -I docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-23/516-t03-dependents-tests/split.py <from> <to>
falsifier: a develop-to-main gate red in a dependent's test that a builder started at develop's tip had built on, or that took longer to mend there than the builders' runs cost
threshold: more than 1 such red in a week since S1991 (GUESS; more than 3 before it), or the callers' tests costing promotion more minutes than the stalls they save
cost: a dependent's test broken by a change is met at the develop-to-main gate, after the change is on develop
last-audited: 2026-12-26
cadence-days: 7
---

<!-- PROCESS: CHECK_RUN_AT_LATEST_STAGE.dependents_at_validation -->
`make builder-checks` no longer asks `l7r-gate rust test --dependents`. In the 24 hours to 2026-12-23 14:45Z building those tests took 715
minutes net of waits and running them 268, as much building as the builders' own crates.

**Why it may wait.** The GM ruled on 2026-11-29 that crates built on a changed one are retested at develop-to-main, not
staging-to-develop, unless there is precedent for frequent downstream problems ([check-tier-checks.md](check-tier-checks.md)); the
builders' checks went on running them earlier still. On 2026-12-23 he asked that nothing be recompiled or retested without a strong reason
(`F516/request.md`).

**The precedent against it, weighed.** The step was added (477 T326) after one change to `plan` reddened two `land` tests on develop. In
the measured day 40 of its 65 red lines were two crates' tests, red in task after task. The other 25 were `lane` for 8 tasks and eight
crates for 1 to 3 tasks each. The names of nearly all those tests are no longer kept, so how many were a break the change itself caused
is not known. That is why the falsifier counts the ones the develop-to-main gate meets.

**Where each fault is met now.**

- A changed crate's own tests: still in the builder, those its change reaches; whole at the correctness tier.
- A test that declares it reads a file the change moved, the Makefile's readers among them: at the correctness tier, which picks its crate.
- The tests of a crate that names a public item the change altered, and whether it still compiles: at the correctness tier, since S1991.
- Any other dependent's test: at the develop-to-main gate, which runs every crate. The correctness tier does not run it. 516 T19 took the
  step that compiled the dependents alone out the same day ([builder-steps-taken-out.md](builder-steps-taken-out.md)).

A builder who doubts one dependent runs it by hand: `make rust-test CRATE=<dir> ONLY=<module>`. `test --dependents` itself is gone, as
nothing asked it any longer (519 T06); what picked its tests stays for `test --reaching`, over a builder's own crates.

**The threshold was passed on 2026-12-26 (S1991).** Four such breaks in three days, each found by some later change that touched the broken
crate. The builders still run no dependent's test: promotion tests the crates that name what a change altered
(`CHECK_RUN_AT_LATEST_STAGE.callers_at_promotion`), which hold all four. The count and the cost:
`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/s1991-callers/results.md`.
