# 487-money-bows-servants-trades - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T08 [kind: local/tooling] specs/413-money-tooltip-on-the-record/backfill.md (108,952 bytes, appended to by the record's money tooltip backfill, rust/gate/crates/record/src/record/money.rs) is not declared in docs/settings/md-rolling.jsonl, so every money write session's filing is refused by md-size (487's S1/C1 queue run-ead0cd69, 2026-12-14): declare it rolling and make its appender roll it into parts as tasks-done.md does
      research: rendering
      verify: DONE. reached develop 69ca4f25a0 by the correctness tier's promotion (check-2624), its checks green - ticked there (477 T198, the GM 2026-12-08)
