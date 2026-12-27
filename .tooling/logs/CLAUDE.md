# `.tooling/logs/` - the logs the tools write and read

<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.record_placed_by_who_cites_it -->
Append through the tool that owns a log, never by hand-editing its past rows. Each path but `history-rewrite-301`'s is held once, in
`rust/guard/shared/text/src/logs_dir.rs`; a new log is added there, here, and to `.gitattributes` where two trees append to it. A log
that nothing reviewed cites is not committed: it lives in `<git common dir>/l7r-records/`
(`rust/guard/shared/records/src/records.rs`).

- `review-ledger/` - one row a review finding, a month's rows in numbered files (its own index); `review-ledger-r0.json`, the rows before feature 294.
- `guard-messages.tsv` - each guard message's verdict: `make guard-messages`.
- `deferred-reviews.jsonl` - reviews deferred at a push, each its time and commit.
- `measurement-ruled-out.jsonl` - why a make target reports no figure (`check measurement-doc`), a row a target, written by hand.
- `claims-section-words.jsonl`, `claims-triage-skips.jsonl`, `claims-refingerprint.jsonl` - the claims round's logs: a
  section's words, a triage skipped, an index row carried to a new fingerprint.
- `setting-trials.jsonl` - what each trial of a setting showed, a line a trial, written by the lane's look: `make trials` lists them.
- `work-budget-changes.jsonl` - each change of a hamlet stage's budget, with the GM's words behind it.
- `history-rewrite-301.md`, `history-rewrite-301/` - each commit's old and new id from the 2026-10-01 rewrite of main. The sync and the
  landing read it on `origin/main` to refuse a tree on the old history (`UNRELATED_HISTORY_REFUSED`), so its place and form are theirs.
- `work-budget/` - the newest runs of `make work-budget WRITE=1`, one file a run. The view of the budgets reads the two newest, the
  audit bundle the newest; an older one may be deleted.
