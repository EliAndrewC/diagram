- `results/<run>/commands.sh`, run from the repository root: `.tooling/logs/guard-messages.tsv`'s wordings by kind - count,
  longest, 90th percentile, past the budget and recorded with an `OVER` reason - against the budgets read from
  `rust/guard/src/suite_tools/messages.rs`; then, of the last 50 commits on `develop` changing the record, those adding a row
  past its kind's budget and those adding one with an `OVER` reason.
