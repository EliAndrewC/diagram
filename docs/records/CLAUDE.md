# `docs/records/` - what happened: records a review cites and logs a tool appends to

Look here for the evidence a decision cites or a figure measured before. Append through the tool that owns a record, never by
hand-editing its past rows; a log nothing reviewed cites lives in `<git common dir>/l7r-records/`, described in the header
of `rust/guard/shared/records/src/records.rs`.

<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.record_placed_by_who_cites_it -->
- `review-ledger/` - one row a review finding, a file a month (its own index); `review-ledger-r0.json`, the rows before feature 294.
<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision -->
- `measurements/<date>/<unit>/` - each measurement's script, figures and record, cited by an audit entry, a rule or a code comment. One that a
  process decision rests on goes in that decision's own folder, `docs/process/<IDENT>/measurements/`.
- `session-records/` - the 2026-11-25 hand-over records still cited by a rule or a code comment (those an open task
  cites are in `specs/452-building-plan-followups/session-records/`).
- `work-budget/` - the work-budget run JSON the cohort's work-budget view reads; `work-budget-changes.jsonl`, each budget
  change.
- `guard-messages.tsv` - each guard message's verdict: `make guard-messages`.
- `deferred-reviews.jsonl` - reviews deferred at a push, each its time and commit.
- `measurement-ruled-out.jsonl` - why a measurement reports no figure (`check measurement-doc`).
- `claims-section-words.jsonl`, `claims-triage-skips.jsonl`, `claims-refingerprint.jsonl` - the claims round's logs: a
  section's words, a triage skipped, an index row carried to a new fingerprint.
- `perf-log.md` - a note on the performance runs' store outside the repository, which nothing writes now.
- `phase-1-close.md`, `phase-2-close.md` - what the Rust port's phases measured at their close.
- `history-rewrite-301.md` - every commit's old and new id from the 2026-10-01 history rewrite, read by the land's parity.
