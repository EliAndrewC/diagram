# `claims` - the research claims in the code

A claim is a line under `Research:` in a Rust item's comment, or in a procedure document's section: what the code decides, its label and the
page it rests on. This crate finds the claims, says which are owed a check, writes the bundle an agent checks them from and records its
reply: `make claims-*`, `make impl-check`, `make research-backlog`, `make tunables`. The rows are in
`docs/generated/claims-index.json`, which these tools write.

How a module works, and why, is the comment at the top of its own file: this file says only which to open, and a new module gets one
line here.

| open (under `src/claims/`) | when |
|---|---|
| `commands.rs`, `commands/` | a command's body; `record.rs` is `make claims-checked` |
| `grammar.rs`, `labels.rs`, `item_labels.rs` | how a claim is written; a label at odds with its own words, or with the page's tag |
| `units.rs`, `scope.rs` | which files and items are read for claims |
| `index.rs` | why a claim is owed a check, or is not: the rows and their fingerprints |
| `reads.rs`, `drawn.rs`, `counters.rs` | a claim owed because a constant it reads moved, or the code that draws a section; one cleared because only work counters were added |
| `triage.rs`, `triage/kept.rs` | the cheap first look at what a page's edit touches |
| `bundle.rs`, `context.rs` | what the checking agent is given |
| `reply.rs`, `silent.rs` | an agent's reply read; a finding that says the pages are silent, held until the nearest pages are read |
| `report.rs`, `carry.rs`, `carry/` | `make claims-report`; what the push refuses, and what is carried to a task instead |
| `landing.rs`, `hand_in.rs`, `owed_in.rs`, `flight.rs`, `seam.rs` | what a landing or a hand-in owes; a check still running |
| `ports.rs`, `ports/` | a claim carried when its unit moves or is rebuilt: `make claims-rekey`, `docs/settings/claims-ports.json` |
| `stale.rs`, `tunables.rs`, `backlog.rs` | a page that states an old figure; numbers no source gives; decisions not yet researched |
| `impl_check.rs` | `make impl-check`, and the closing check's question |
| `process.rs`, `process/` | the same machinery over `PROCESS:` citations (`KIND=process`), its rows in `docs/process/claims-index.json` |
