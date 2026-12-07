# REVIEW_OWED_ON_OCCASION: a mandated review is held on the occasion it is owed

## The decision

Each independent review the project mandates is held when its occasion arises - a Mode B map is reviewed before it ships - and the shipping refuses the work while the review is owed.

## Its guards

| rule | mechanism |
|---|---|
| a spec is reviewed before implementation (XVI); a Mode B map before it ships | [`scripts/gates/review-gate.sh`](../../../scripts/gates/review-gate.sh), run by `sync-with-main.sh` at PUSH time |
