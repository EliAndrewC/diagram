# `process_claims` - the claims of process decisions

A `PROCESS:` comment is a claim that the unit it sits in follows a process decision. This crate reads the citations, says which are owed a
check, writes the bundle an agent checks them from and records its reply: `make claims-*` with `KIND=process`, the rows in
`docs/process/claims-index.json`. The research record's claims are [`claims`](../claims/CLAUDE.md)', which is built on this crate; nothing
here names that one.

| open (under `src/`) | when |
|---|---|
| `process.rs` | a command's flags and body, a verdict line refused |
| `process/cite.rs` | how a citation is written and read, for `check process-idents` too; `process/each.rs` reads many files side by side |
| `process/found.rs`, `process/owed.rs` | the unit a citation sits in and its fingerprint; why it is owed a check |
| `process/bundles.rs` | what the triage and the judging agent are given |
| `process/merge.rs` | a claims index and its store merged by key, for the landing's carry |
| `items.rs` | a Rust file's items, and a Markdown section's blocks |
| `rows.rs`, `saved.rs` | an index read and written; the rows a write keeps because this tool could not read their file |
| `reply.rs`, `triage.rs` | an agent's verdict lines; a triage's reply refused or recorded |
| `verbs.rs` | the command line both kinds of claim share, and what a command prints |
