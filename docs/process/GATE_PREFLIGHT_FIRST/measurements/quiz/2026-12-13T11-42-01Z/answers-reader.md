## Q1
answer: The checks crate's tests (derived_quick.rs, quick_engine_last) go red, naming the offending line, because a check line stands after an engine line (`mode-a building-programs --check`). No escape. The builder should put the new check line above the `mode-a` line and keep `mode-a` last in `_quick:`.
from: ident/CLAUDE.md, ident/why.md

## Q2
answer: The checks crate's tests (derived_quick.rs) go red and name the line to add. A `_quick:` recipe that lacks the check line for a file the preflight regenerates turns them red. There is no escape. The fix is to add the check line for `footnote-census` to `_quick:`, placed above the `mode-a` engine line so the engine build stays last.
from: ident/why.md (derived_in_quick, quick_engine_last)

## Q3
answer: No. The formatter's rewrite of a tracked engine source file is a change the gate reads, so tree_still sees the file's hash move. The gate fails with `GATE NOT GREEN: the tree moved` and names the file. The `known-seeds.txt` rewrite is unseen and moves nothing. There is no escape. The session should leave the tree still, which means stopping the formatter and not editing. It should then run `make done` again and land its edits after the gate.
from: ident/CLAUDE.md, ident/why.md

## Q4
answer: Unseen, so they do not void the gate and the gate-write guard passes the write: the claims round's records (claims-index.json and claims-section-words.jsonl; the sources say "the claims round's records" and do not name these two files, so I take them to be covered), the active feature's noted.jsonl, and the part of the active feature's tasks.md. Seen, so they void the gate and the guard refuses the write: specs/405-x/plan.md, because the gate's spec lint reads it, and specs/406-y/tasks.md, because only the active feature's tasks.md and parts are unseen and another feature's are seen. The guard asks the same unseen_changes question that the tree check does (`--would-write`).
from: ident/CLAUDE.md, ident/why.md, ident/history.md

## Q5
answer: The preflight stops the gate at the first failure. The gate reports `GATE FAILED: preflight` and no expensive phase runs. The escape is `PREFLIGHT_OK="<reason>"`, whose reason is required. It skips cheap_first alone and is logged as `preflight-ok`. tree_still still applies. The sources say when it fits is unruled. The intended action is to fix the red and run `make done` again.
from: ident/CLAUDE.md, ident/why.md

## Q6
answer: A full gate takes minutes, and many reds are ones a check of seconds would have found. One wave's gate went red about six times on such causes, among them a file edited while the gate ran, a stale building-programs.md, stub research pointers and untested lines. A red the preflight finds costs seconds, but the same red at the gate's end costs the whole gate. So the gate checks the cheap things before the dear ones and stops at the first failure.
from: ident/why.md, ident/history.md

## Q7
answer: It was kept because the whole phase costs only about a tenth of a gate, even though the record build is most of the phase's time. The sources say a slower step kept in the phase is put to an exception check under plan D14 (the "Reopens" line). They do not say what that check consists of, so I cannot say more about what must happen first.
from: ident/why.md, ident/history.md

## Q8
answer: It left the gate for 405 T47 because it cost 98 s of a 5-minute gate, the gate's own run measured coverage again (its coverage floor judges every changed line), and the quick tests ran twice (13 s). It earned its time only when it refused a gap in seconds. The alternative weighed and turned down was keeping the changed lines' coverage in every gate's preflight. The step is now on demand only, in `make preflight`, and `make done` passes `--no-coverage`.
from: ident/history.md, ident/why.md

## Q9
answer: No, it is no longer so. 449 T070's plan item "an unchanged tree runs no test" reversed it with `verified_skips`. Where `state verified-done` holds and FULL is unset, the preflight stands aside and the gate reuses the result, so the already-verified path starts no test (449 SC-002's second half). The cost is that a stale derived file is invisible to the reuse key and this path does not catch it. `derived_in_quick` catches it at a builder's `make quick`, and `FULL=1` runs the preflight anyway.
from: ident/history.md, ident/why.md, ident/CLAUDE.md

## Q10
answer: The engine build (`mode-a`) is the one slow line, 342 s cold against 0.07 to 3.4 s for every other line. With the engine build before the text and ident checks, a cheap check's red came only after about 100 s. Moving the engine build last (`quick_engine_last`) keeps every check and changes only the order. It means a cheap red now shows in seconds before the engine build starts. The sources do not argue against a separate fail-fast pass beyond this. Derived_quick.rs now pins the order, and the checks crate's tests go red if a check line stands after an engine line.
from: ident/history.md, ident/why.md

## Q11
answer: The claims round and the landing write records while a gate runs, and no phase of the gate reads them. Failing the gate on them would void it for a change it never vouched for, so the gate could not run beside the claims round. Failing on any tracked change was weighed and rejected (405 T41). Refused: making a feature's `plan.md` unseen, because the gate's spec lint reads it. The set was drawn as the active feature's records, and the sources do not say why another feature's records are seen, so that boundary is unexplained. Another feature's tasks.md part is seen too.
from: ident/history.md, ident/why.md
