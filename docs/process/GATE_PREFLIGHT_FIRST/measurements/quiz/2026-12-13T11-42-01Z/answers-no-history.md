## Q1
answer: The checks crate's tests (derived_quick.rs) go red, naming the check line that stands after an engine line. There is no escape. The builder should move the `mode-a building-programs --check` line last in `_quick:`, so the new check line sits above it.
from: CLAUDE.md, why.md

## Q2
answer: The checks crate's tests (derived_quick.rs) go red, because a derived file the preflight regenerates has no check line in `_quick:`. They name the line to add. There is no escape. The fix is to add that check line to `_quick:`, placed before the mode-a engine line.
from: why.md

## Q3
answer: No. The formatter rewrote a tracked file in the gated tree, and that counts as a move. `known-seeds.txt` is unseen, so it moves nothing. The tree check fails the gate with `GATE NOT GREEN: the tree moved`, naming the file. There is no escape. The session should leave the tree still, run `make done` again, and land the edit after.
from: CLAUDE.md, why.md

## Q4
answer: Unseen, so they do not void the gate and the guard lets them through: the claims round's records (claims-index.json and claims-section-words.jsonl, as I read "the claims round's records"), the active feature's noted.jsonl, and tasks.md with the part it rolled over into. Seen, so they void the gate and the guard refuses them: the active feature's plan.md, and another feature's (406-y) tasks.md, since only the active feature's records are unseen. Only the claims-index.json and claims-section-words.jsonl classification is inferred. The files name neither one explicitly.
from: CLAUDE.md, why.md

## Q5
answer: The first failure stops the gate with `GATE FAILED: preflight`, and no expensive phase runs. `PREFLIGHT_OK="<reason>"` skips the preflight phase (cheap_first) alone, and it is logged as `preflight-ok`. `tree_still` stands. The case for the escape is unstated. The advice is to fix the named red and run `make done` again.
from: CLAUDE.md, why.md

## Q6
answer: A red the preflight finds costs seconds. The same red found at the end of the gate costs the whole gate, which takes minutes. Many past gate reds had causes a seconds-long check would have found, so the gate checks what is cheap before what is dear.
from: why.md

## Q7
answer: It was kept because the whole phase costs about a tenth of a gate, even though the record build was most of it. What 375's plan says must happen before a slower step is kept: cannot tell.
from: why.md

## Q8
answer: The changed lines' coverage left the preflight because the gate's own coverage floor already judges every changed line. The alternative that was weighed and turned down: cannot tell.
from: why.md

## Q9
answer: No. Where `state verified-done` holds and `FULL` is unset, the preflight now stands aside and the gate reuses the green. The reuse path starts nothing, and the preflight would start `make quick`. A stale derived file is invisible to the reuse key, so `derived_in_quick` catches it at a builder's `make quick`, and `FULL=1` still runs the preflight.
from: CLAUDE.md, why.md

## Q10
answer: Partly answerable. The engine build is the one slow line of `make quick` (342 s cold, against 0.07 to 3.4 s for the rest), so putting it last means a red on a cheap check shows up in seconds, before the build. A test in the checks crate pins the order. Why a separate fail-fast pass was turned down: cannot tell.
from: why.md

## Q11
answer: The claims round and the landing write records while a gate runs, and no phase reads them. Failing the gate on them would void it for a change it never vouched for. `known-seeds.txt` is the one tracked file the gate writes itself. Any other path is a move. What widening of the set was weighed and refused: cannot tell. The files say only that another feature's records are seen, and call the reason for that unexplained.
from: why.md
