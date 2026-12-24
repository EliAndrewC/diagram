# SPEC_REVIEWED_BEFORE_BUILD: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "a spec is reviewed before implementation (XVI);" (line 52) moved verbatim from `docs/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `scripts/gates/review-gate.sh`.

Extended by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "A TRIAL RUNNING PUSHES UNREVIEWED (feature 438, the GM 2026-" (line 2), and a paragraph of its decision. Cited by `scripts/gates/review-gate.sh` (its trial clause), already on its enforcement list.

## 2026-12-23

Feature 502 T20: the trial form's exemption removed with the form itself, which the GM's sign-off of 2026-12-22 drops (`specs/495-task-procedures-by-kind-3/question-lists/checklists-in-use.md`, "Trial"). Taken out of `decision.md`: the paragraph on feature 438 and the guard table's row on a running trial. A spec that says `**Form**: trial` now owes its verdict as any spec does, running or Done, engine changed or not. `scripts/gates/review-gate.sh` loses its trial clause and message, and `spec_owes` (`rust/gate/crates/arbiter/src/arbiter.rs`) its engine-changed argument, which that exemption alone read. The three trials left running (456, 457, 458) are `Withdrawn` with no tasks.md, so they owe nothing.
