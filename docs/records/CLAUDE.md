# `docs/records/` - what happened: records a review cites

<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.record_placed_by_who_cites_it -->
Look here for the evidence a decision cites or a figure measured before. The logs the tools append to are in
`.tooling/logs/` (its `CLAUDE.md`); a log nothing reviewed cites lives in `<git common dir>/l7r-records/`, described in the header of
`rust/guard/shared/records/src/records.rs`.

<!-- PROCESS: DOCS_IN_ONE_TREE_BY_KIND.measurement_with_its_decision -->
- `measurements/<date>/<unit>/` - each measurement's script, figures and record, cited by an audit entry, a rule or a code comment. One that a
  process decision rests on goes in that decision's own folder, `docs/process/<IDENT>/measurements/`.
- `session-records/` - the 2026-11-25 hand-over records still cited by a rule or a code comment (those an open task
  cites are in `specs/452-building-plan-followups/session-records/`).
- `perf-log.md` - a note on the performance runs' store outside the repository, which nothing writes now.
- `phase-1-close.md`, `phase-2-close.md` - what the Rust port's phases measured at their close.
- `history-rewrite-301.md` - every commit's old and new id from the 2026-10-01 history rewrite, read by the land's parity.
