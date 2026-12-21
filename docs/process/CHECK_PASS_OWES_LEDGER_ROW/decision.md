# CHECK_PASS_OWES_LEDGER_ROW: every pass of a check owes its ledger row

## The decision

Each return of a check is logged with its cost, and each owes a measured row in the review ledger, so how often the checks pay off can be read; a commit is told what is owed, and the push refuses until each has its row. The GM, 2026-10-10. The record of his words: `specs/371-ledger-rows-for-verdicts/request.md`.

## Its guards

| rule | mechanism |
|---|---|
| EVERY CHECK'S PASS OWES ITS LEDGER ROW (feature 371; the GM 2026-10-10: *"a log of when our subagent checks find something that needs to be changed and when they don't, so that we can see how often they are paying off"*; feature 328 ran 26 glyph checks and wrote none of their rows): each return of a check in the ledger's `CHECKS` (`rust/guard/shared/records/src/ledger.rs`) is logged with its `make review-cost` cells (`rust/guard/shared/check_rounds/src/checks/passes.rs`, into `<git common dir>/check-passes.jsonl`; a resumed agent's every return is its own pass, the same return seen twice is one), and a pass is answered by a measured row of that check carrying those cells. A commit is told what is owed, never refused; the push refuses until each has its row | `rust/guard/shared/check_rounds/src/checks/passes.rs`, `l7r-gate reviews ledger-owed` (`make ledger-owed`; `rust/gate/crates/reviews/src/reviews/ledger_passes.rs`, feature 449 T83), `ledger_hooks.rs` (the report), `sync-with-main.sh` (`LEDGER_ROWS_OK`); `tests/hooks/test-ledger-hooks.sh` 6, `test-sync-with-main.sh` 17 |

## Its knobs

| knob (where) | value | label | the data that retunes it |
|---|---|---|---|
| `CHUNK` (shared `checks/scan.rs`) | 64 KiB | GUESS (451 T508) | the check state's read time by chunk size |
