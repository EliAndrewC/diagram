## Q1
answer: The checks crate's tests (derived_quick.rs) go red, naming the check line that stands after an engine line. No escape. The builder should put the new line before the `mode-a building-programs --check` line, so that `mode-a` (the engine build) stays last in `_quick:`.
from: CLAUDE.md (quick_engine_last); why.md (quick_engine_last)

## Q2
answer: The derived_quick.rs test in the checks crate goes red. It reads each target of `DERIVED` against its `CHECKED` table, and a target with no row turns it red. It names both fixes: the check line in `_quick:` and the row in `CHECKED`. Adding the `_quick:` line alone leaves it red. There is no escape. The fix is to add the check line to `_quick:` (it must come before the `mode-a` line) and also the matching row in `CHECKED`.
from: why.md (derived_in_quick); CLAUDE.md

## Q3
answer: No. The formatter's rewrite of a tracked engine file in the gated tree is a change the gate reads, so it is a move. `known-seeds.txt` is the one tracked file the gate writes itself, so it is unseen and does not count. The gate fails with `GATE NOT GREEN: the tree moved`, naming the file, even though every phase passed. `tree_still` has no escape. The session should stop the formatter, leave the tree still and run `make done` again.
from: CLAUDE.md (tree_still, unseen_changes); why.md (tree_still, unseen_changes)

## Q4
answer: Voiding the gate: the edit to specs/405-x/plan.md (a feature's plan.md is seen, because the spec lint reads it) and the edit to specs/406-y/tasks.md (another feature's records and parts are seen). Not voiding: noted.jsonl and the rolled-over part of the active feature 405-x, which are unseen. docs/records/claims-section-words.jsonl (the kept section words) is also unseen. For docs/generated/claims-index.json I cannot tell: the sources do not list it among the unseen records, and "any other path is a move" would make it a move, but they never say outright that it is not covered. The gate-write guard asks the same question as the tree check. A write to an unseen path is one it passes, because it cannot void the gate. A write to a seen path is a move, and the guard's answer for it is that it would void the gate. What the guard then refuses, and its escape, belong to another decision (485 T25) that I don't have.
from: why.md (unseen_changes); history.md (the unseen-changes entries)

## Q5
answer: The first failure stops the whole gate (`GATE FAILED: preflight`) before any expensive phase runs. The escape is `PREFLIGHT_OK="<reason>"`. It skips the `cheap_first` preflight alone and is logged as `preflight-ok`. It is for a filed red in a check the change cannot affect, and the reason must name the owning task. `tree_still` still applies. Any other red should be fixed, then `make done` run again.
from: CLAUDE.md (cheap_first, Escape); why.md (cheap_first)

## Q6
answer: A full `make done` takes minutes, and the red it ends on is often one a check of seconds would have found. A red found in the preflight costs seconds, but the same red found at the gate's end costs the whole gate. So the cheap checks run first and the gate stops at the first failure.
from: why.md

## Q7
answer: It was kept because the phase costs only about a tenth of a gate, even though the record build is most of the phase. This was plan amendment 2. If a slower step is to be kept in the preflight, plan D14 puts it to an exception check. The sources do not say what that check is.
from: why.md (cheap_first); history.md (first entry, "Reopens")

## Q8
answer: It left because the step cost 98 s of a 5-minute gate, the gate's own run measured coverage again, and the quick tests ran twice (13 s). Of the preflight's refusals, the coverage step caused about 2 of 8, and one of those was wrong. The gate's own 100% floor judges every changed line minutes later anyway. Coverage is now only on demand (`make done` passes `--no-coverage`). The alternative weighed and rejected was reusing the step's coverage pass inside the gate. The gate measures coverage over the full suite, which is a different run.
from: history.md (the coverage step entry)

## Q9
answer: No, it is not still so. 449 T070's plan item "an unchanged tree runs no test" reversed it. Now where `state verified-done` holds and `FULL` is unset, the preflight stands aside and the gate reuses, so the already-verified path starts no test (`verified_skips`). The reason is that the reuse path would otherwise start `make quick`. The limit is that a stale derived file is invisible to the reuse key. `derived_in_quick` catches it at a builder's `make quick`, and `FULL=1` runs the preflight anyway.
from: history.md (the preflight on a verified tree); why.md (verified_skips); CLAUDE.md

## Q10
answer: make already stops a recipe at its first red line, so putting the cheap lines first already is the fail-fast pass. A separate pass would run the cheap checks twice on every green. Every check was kept and only the order changed, with the `mode-a` engine build last. This bought a quick return on a cheap red. With the engine stale, a red on a planted `escapes_backticked` came back in 3.6 and 7.4 s, against 62.2 and 23.7 s in the old order.
from: history.md (`make quick`'s order); why.md (quick_engine_last)

## Q11
answer: The gate has to run beside the claims round, which writes records the gate does not read. Failing the gate on those records would void it for a change it never vouched for, and it was killed once at a cost of 5 minutes of machine time. Widening to any file whose semantic id is unchanged (a docstring or comment edit) was weighed and refused. The gate stamp's own semantic id decides, so the tree check and the stamp cannot disagree. (Failing on any change at all was also rejected.)
from: history.md (the every-change entry, 405 T41, plan D15); why.md (unseen_changes, tree_still)
