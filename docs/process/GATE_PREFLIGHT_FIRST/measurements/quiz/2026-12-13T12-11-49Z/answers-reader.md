## Q1
answer: The checks crate's tests go red (derived_quick.rs, quick_engine_last), naming the check line that stands after an engine line. The check is correct, but a check line after the `mode-a building-programs --check` line breaks the order rule. The builder should put the new line before the `mode-a` line, so `mode-a` stays last in `_quick:`. There is no escape.
from: CLAUDE.md, why.md (quick_engine_last)

## Q2
answer: The checks crate's test (derived_quick.rs) goes red. A DERIVED target with no row in its `CHECKED` table fails it, and the failure names both fixes. The fix is to add the check line for `footnote-census` in `_quick:` and also its row in `CHECKED`. Adding only the `_quick:` line leaves it red. There is no escape.
from: why.md (derived_in_quick), CLAUDE.md

## Q3
answer: No. The formatter's rewrite of a tracked engine source file is a move, because it is a tracked file the gate reads and not one of the unseen set. `tree_still` fails the gate with `GATE NOT GREEN: the tree moved` and names the file, even though every phase passed. The `known-seeds.txt` rewrite is unseen, so it does not matter. The session should leave the tree still (stop the formatter), run `make done` again, and land the edit after. There is no escape.
from: CLAUDE.md (tree_still, unseen_changes), why.md

## Q4
answer: Unseen, so they do not void the gate, and the gate-write guard passes a write to each. These are docs/generated/claims-index.json and docs/records/claims-section-words.jsonl (the claims round's records), the append to the active feature's specs/405-x/noted.jsonl, and the append to a tasks.md part of the active feature. Seen, so they void the gate, and the guard refuses a write to each. These are the edit to specs/405-x/plan.md (a feature's plan.md is seen, because the spec lint reads it) and the edit to specs/406-y/tasks.md (another feature's tasks.md is seen, because only the active feature's records and parts are unseen).
from: CLAUDE.md, why.md, history.md

## Q5
answer: The first failure stops the gate with `GATE FAILED: preflight`, before any expensive phase, so the rest of the gate does not run. The escape is `PREFLIGHT_OK="<reason>"`. It skips `cheap_first` alone, needs a reason, and is logged as `preflight-ok`. `tree_still` stands. The sources name no case it is for.
from: CLAUDE.md, why.md, history.md

## Q6
answer: A full `make done` takes minutes, and a red it ends on is often one a check of seconds would have found. A red the preflight finds costs seconds, but the same red at the gate's end costs the whole gate. One wave (372's wave 106) went red about six times on such causes: a file edited while the gate ran, `building-programs.md` stale twice, stub research pointers, and two untested lines.
from: why.md, history.md

## Q7
answer: It was kept because the whole phase costs about a tenth of a gate. The weighing was recorded as plan amendment 2. On what must happen before a slower step is kept, history.md says only that plan D14 puts a slower step kept in the phase to an exception check. The sources I have do not say more than that.
from: why.md (cheap_first), history.md

## Q8
answer: It left the gate in 405 T47 (plan D25) because it cost 98 s of T19's 5-minute gate. The gate's own run measured coverage again, and the quick tests ran twice (13 s). The gate's own 100% floor judges every changed line minutes later anyway. The step now runs on demand, because `make done` passes `--no-coverage`, and it is kept as a door for `make preflight`. The alternative weighed and rejected was reusing the step's coverage pass inside the gate. It was rejected because the gate measures coverage over the full suite, which is a different run.
from: history.md

## Q9
answer: No. 449 T070's plan item "an unchanged tree runs no test" reversed it, as `verified_skips`. On a tree `state verified-done` holds as verified (with `FULL` unset), the preflight stands aside, so `make done`'s already-verified path starts no test (449 SC-002's second half). The cost is that a stale derived file is invisible to the reuse key. `derived_in_quick` catches it at a builder's `make quick`, and `FULL=1` runs the preflight anyway.
from: history.md, why.md, CLAUDE.md

## Q10
answer: make already stops a recipe at its first red line, so putting the cheap lines first is itself the fail-fast pass. A separate pass would run the cheap checks twice on every green. The reorder (`quick_engine_last`) kept every check and changed only the order, with `mode-a` last. It bought a fast red. With the engine stale, a planted `escapes_backticked` red came back in 3.6 and 7.4 s, against 62.2 and 23.7 s in the old order.
from: history.md, why.md

## Q11
answer: The claims round and the landing write records while a gate runs, and no phase of the gate reads them. Failing the gate on them would void it for a change it never vouched for. The gate could not run beside the claims round otherwise (405 T41). The widening weighed and refused was passing any file whose semantic id is unchanged, rather than only `.py` files outside the byte-hashed areas. It was refused so that the tree check and the gate stamp's own semantic id cannot disagree. Since 449 T247 deleted `codeid.py`, a docstring-only edit is no longer unseen, and unseen now means same bytes.
from: history.md, why.md, CLAUDE.md
