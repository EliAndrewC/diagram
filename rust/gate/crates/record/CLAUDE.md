# `rust/gate/crates/record/` - `l7r-gate record <verb>`, the dispatch

`record.rs`'s `cli` sends most verbs to the crate that holds them (`archive`, `bundle`, `downloads`, `owed`, `registry`, `research`, `semantic`, `trials`, `uncited`): read that match first. The verbs that live here:
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `record.rs` | `canon`, `money-conversions`, `found` |
| `record/apply_edits.rs`, `apply_edits/` | `make apply-edits`: a check agent's edits applied, and its round settled |
| `record/reserve.rs` | `make reserve`: the next number of a question, glossary word or registry entry |
| `record/sources.rs` | `sources` and `attempts`: the ledger of what was consulted |
| `record/fragment_move.rs` | a question moved with every pointer to it |
| `record/stale_terms.rs` | where an old value still stands |
| `record/places.rs` | the turns `check-bundle`, `record-owed`, `apply-edits` and `modal-bundle` take on the machine |
| `record/money.rs` | `money-candidates`: amounts not yet marked |
| `record/merge_answers.rs` | a restored store's check answers merged into this one's |
