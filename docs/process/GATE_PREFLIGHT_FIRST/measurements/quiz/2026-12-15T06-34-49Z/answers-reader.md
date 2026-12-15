## Q1
answer: A check line standing after an engine line (the `mode-a building-programs --check` line) turns the checks crate's tests red (derived_quick.rs), naming the offending line. No escape. The builder should instead put the new cheap line before the engine line, so the `mode-a` line stays last in `_quick:`.
from: ident/why.md (quick_engine_last), ident/CLAUDE.md

## Q2
answer: The checks crate's test (derived_quick.rs) reads each DERIVED target against its CHECKED table and goes red for the new target with no row. It names both fixes: the check line in `_quick:` and the row in `CHECKED` in derived_quick.rs. The fix is to add both, because the `_quick:` line alone leaves it red. No escape.
from: ident/why.md (derived_in_quick)

## Q3
answer: No. The formatter's rewrite of a tracked engine source file in the gated tree is a move, since only listed paths are unseen, so tree_still fails the gate (`GATE NOT GREEN: the tree moved`) and names the file. The rewrite of docs/settings/known-seeds.txt is unseen and moves nothing. There is no escape. The session should leave the tree still (stop the formatter), run `make done` again, and land the edit after.
from: ident/CLAUDE.md (tree_still, unseen_changes), ident/why.md

## Q4
answer: The claims round's records (claims-index.json and claims-section-words.jsonl, as I read the claims round's records in preflight.rs's RECORDS, whose contents the files do not list), the active feature's noted.jsonl, and the part tasks.md rolled over into are all unseen. They do not void the gate, and the guard's question lets those writes pass. An edit to specs/405-x/plan.md voids the gate, because a feature's plan.md is seen (the gate's spec lint reads it), and the guard refuses it. An edit to specs/406-y/tasks.md also voids the gate, because only the active feature's tasks.md and parts are unseen and another feature's are seen. The guard refuses that write as well.
from: ident/why.md (unseen_changes), ident/CLAUDE.md, ident/history.md

## Q5
answer: The first failure stops the gate (`GATE FAILED: preflight`) before any expensive phase, so the rest of the gate does not run. The escape is `PREFLIGHT_OK="<reason>"`. It skips cheap_first alone, needs a reason, and is logged as `preflight-ok`. tree_still stands. The files do not say when it fits. Normally the builder should fix the red the preflight names and run `make done` again.
from: ident/CLAUDE.md, ident/why.md

## Q6
answer: A full `make done` takes minutes, and a red it ends on is often one a check of seconds would have found. A red the preflight finds costs seconds, but the same red at the gate's end costs the whole gate. One wave's gate (372's wave 106) went red about six times on such causes: a file edited while the gate ran, building-programs.md stale twice, stub research pointers in found rows, and two untested lines.
from: ident/why.md, ident/history.md

## Q7
answer: It was kept because the phase costs about a tenth of a gate, even though the record build is most of the phase. Plan D14 puts a slower step kept in the preflight to an exception check. The files do not say more about what that check involves.
from: ident/why.md (cheap_first), ident/history.md

## Q8
answer: The step ran the changed lines' coverage in every gate. It was 98 s of T19's 5-minute gate, the gate's own run measured coverage again, and the quick tests ran twice (13 s). It earned its time only when it refused a gap in seconds, and the gate's own 100% floor judges every changed line minutes later (D25). Coverage went on demand, as `make preflight` only, and `make done` passes `--no-coverage`. The alternative weighed and rejected was reusing the step's coverage pass inside the gate. It was refused because the gate measures coverage over the full suite, which is a different run.
from: ident/history.md (the coverage step, 405 T47)

## Q9
answer: No, it is no longer so. 449 T070's plan item "an unchanged tree runs no test" reversed it (`verified_skips`, commit 919438218b). On a tree the gate has already verified, with FULL unset, the preflight stands aside, so `make done`'s already-verified path starts no test (449 SC-002's second half). The cost is that a stale derived file is invisible to the reuse key. `derived_in_quick` catches it at a builder's `make quick` instead, and `FULL=1` runs the preflight whatever the key says.
from: ident/history.md, ident/why.md

## Q10
answer: make already stops a recipe at its first red line, so putting the cheap lines first in `_quick` is itself the fail-fast pass. A separate pass would run the cheap checks twice on every green. Every check was kept and only the order changed, with the engine build `mode-a` last. It bought a faster red. With the engine stale, a red on a planted `escapes_backticked` came back in 3.6 and 7.4 s, against 62.2 and 23.7 s in the old order.
from: ident/history.md (477 T409), ident/why.md

## Q11
answer: The claims round writes records while a gate runs, and no phase of the gate reads them. Failing the gate on them would void it for a change it never vouched for, and the gate could not run beside the claims round (405 T41). The widening refused was passing a change as unseen for any file whose semantic id is unchanged, such as a docstring or comment edit, not just the `.py` files outside the byte-hashed areas. The stamp's own semantic id decides, so the tree check and the stamp cannot disagree. (Later, 449 T247 deleted codeid.py, so unseen now means the same bytes, path and bytes alone.) Failing on any tracked change was also rejected.
from: ident/history.md, ident/why.md
