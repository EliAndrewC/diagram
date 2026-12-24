# CHECKS_DECIDE_THEN_FREEZE: a check waits for its task's decisions, and what it checks is frozen while it runs

## The decision

A record, claims or review check is dispatched only after its task's decisions have their verdict, and the page or pop-up it checks is frozen while it runs: once its round returns, only that round's own edits go in until its checks are answered, and no check is sent again into a round still running. Feature 375 (FR-003), measured on 372, where one question went through about four rounds of checks because its page was edited while they ran. Labeled a convention: the row quotes no ruling of the GM's.

## Its guards

| rule | mechanism |
|---|---|
| DECIDE, THEN FREEZE (feature 375, FR-003; measured on 372: 0105 went through about four rounds of five to seven checks in wave 108 because the page was edited while its checks ran): a record, claims or review check waits for its task's decisions' verdict (the plan-stage review, or `make decide` on a plan section naming the task); a page or pop-up is frozen while a check on it runs; once its round returns only the round's own EDIT blocks go in (`make apply-edits`, or by hand within a block) until the checks are answered; a check is not re-sent into a round still running; `make check-closed` closes only a check silent past 90 minutes, logged | `rust/guard/shared/check_rounds/src/checks.rs` (state in `<git dir>/checks-open.json`; the plan reviews' holds in `plan-holds.json`, each page's earlier texts in `check-versions/`, the records of checks ended two days ago in `checks-ended.jsonl`, all beside it: `checks/store.rs`), `checks-hooks` (launch, return), `record-edit-hooks` (the freeze), `check-bundle-hooks` and the pair-hooks guard (decide first; `rust/guard/run_state/src/guards/pair_hooks/review.rs`), `l7r-gate plan` (task sections); `tests/hooks/test-checks-hooks.sh`, `tests/tooling/test_hm_checks.py`, `test_plan_gate.py` |
