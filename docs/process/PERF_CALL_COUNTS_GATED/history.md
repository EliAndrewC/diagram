## 2026-10-26: the call counts in place of the timing bands (427 T03, plan 427 D3)

- **Weighed**: bands on the timings, flagged at a push, against the call counts, recorded beside them and refused past a line; and,
  for a pair taken on two versions, flagging it against refusing to compare it. The GM's words are in
  `specs/427-call-volume-refactors/request.md`, section 4; the design is `call-count-flag.md` beside it.
- **Taken**: `calls_refuse_push`, `uncomparable_refused`, `arbiter_accept_clears`, `timings_printed` and `records_unowed`. The
  accept is the arbiter's and not the GM's, by his ruling there.
- **Rejected**: a timing band: four features had tuned one against noise, and identical code on one build machine crossed the
  first band in five of six comparisons (`call-count-flag.md`). A pair on two versions only flagged: D3 has it never pass silently.
- **Reopens**: counts of one commit that differ from run to run by a share near the lines.

## 2026-11-07: retired with the engine it counted (444 T39, 449 T223)

- **Weighed**: for each make target left with no rule, wiring it to the tool that does its job now, or removing it with its callers
  (449 T223).
- **Taken**: retired. 444 T39 deleted the Python engine and `perf_review.py` with it (ea5638968e); the push's call, which then
  passed every push having read nothing, went on 2026-11-19 with 449 T223 (0559cff934).
- **Rejected**: keeping the call: the Rust stages have no Python calls to count, and their counted work is held to a budget, a rule
  `TIME_THE_GOAL_COUNT_THE_GATE` now records.
- **Reopens**: a gate on call counts proposed again.
- **Measurements**: how the refusal did in its life
  - `2026-12-24T14-40-32Z`: of the three pairs recorded, two owed an accept - 435's, a wanted revert, up 20.3%, and 427's, two
    stages up in a total down 54.0% - and no ask on the refusal's subject is in any feature's `arbiter.jsonl`. Whether those pushes
    were refused is not recorded, so the lines were never tuned on a case.
