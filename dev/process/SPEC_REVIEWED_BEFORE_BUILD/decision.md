# SPEC_REVIEWED_BEFORE_BUILD: a spec is reviewed before it is implemented

## The decision

A feature's spec is reviewed by an independent reviewer before its implementation ships (constitution XVI); the shipping refuses work whose spec review is missing.

Feature 438 added, the GM 2026-10-27 choosing the trial form: a spec marked `**Form**: trial` pushes without its fidelity verdict while it is not Done and the push changes nothing under `l7r/` on net; Done, or a net engine change, owes the verdict as any spec.

## Its guards

| rule | mechanism |
|---|---|
| a spec is reviewed before implementation (XVI); a Mode B map before it ships | [`scripts/gates/review-gate.sh`](../../../scripts/gates/review-gate.sh), run by `sync-with-main.sh` at PUSH time |
| A TRIAL RUNNING PUSHES UNREVIEWED (feature 438, the GM 2026-10-27 chose the trial form: measure first, review once on fixed evidence): the review gate passes a spec with `**Form**: trial` and no fidelity verdict while its status is not `Done` and the push changes nothing under `l7r/` on net; Done, or a net engine change, owes the verdict as any spec. The refusal says which, and how to clear it (revert the spike, or take the one review). | [`scripts/gates/review-gate.sh`](../../../scripts/gates/review-gate.sh), its trial clause; `tests/hooks/test-review-gate.sh` (cases t1-t4) |
