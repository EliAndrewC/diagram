- `results/<UTC>/measure.sh <ref> <out dir>`, run from a tree: `counts.tsv`, the logged passes no row of the ref's ledger answers, by
  day and by check; `firings.txt`, the ledger guard's firings and the push's ledger escapes from the guard log.
- The sources: `<git common dir>/check-passes.jsonl`, the ref's `.tooling/logs/review-ledger/`, `make guard-log`.
- Read it at `staging`, where rows are filed before main has them. The day's own passes may still be waiting for their write.
- `make review-census` totals what each check found: the answer the rows are kept for, not a measure of this rule.
