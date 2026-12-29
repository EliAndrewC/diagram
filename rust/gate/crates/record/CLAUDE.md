# `rust/gate/crates/record/` - `l7r-gate record <verb>`, the dispatch

`record.rs`'s `cli` sends most verbs to the crate that holds them (`archive`, `bundle`, `downloads`, `owed`, `registry`, `research`, `semantic`, `trials`, `uncited`): read that match first. `found`, `stale-terms` and `stale-dirs` are
the `spec_files` crate's, sent there before this one is asked. The verbs that live here:
Paths are under `src/`.

| file | look here when |
|---|---|
| `record.rs` | `canon`, `money-conversions` |
| `record/apply_edits.rs`, `apply_edits/` | `make apply-edits`: a check agent's edits applied unless the page is frozen, and its round settled |
| `record/reserve.rs` | `make reserve`: the next number of a question, glossary word or registry entry |
| `record/sources.rs` | `sources` and `attempts`: the ledger of what was consulted |
| `record/fragment_move.rs` | a question moved with every pointer to it |
| `record/places.rs` | the turns the record's heavy commands (`HEAVY`, the arbiter's bundle among them) take on the machine |
| `record/money.rs` | `money-candidates`: amounts not yet marked |
| `record/merge_answers.rs` | a restored store's check answers merged into this one's |
