# `rust/gate/crates/owed/` - which record and pop-up checks a change owes

The one answer to what is owed and what answered it.
Paths are under `src/`. What each crate builds on is `rust/gate/CLAUDE.md`'s table; how a module works and why is its head comment.

| file | look here when |
|---|---|
| `record/owed.rs`, `record/delta.rs` | `make record-owed`; what one run reads of the repository |
| `record/owed/answers.rs`, `reply.rs` | the answers kept under `<git common dir>/record-checks/`; a check agent's reply read |
| `record/owed/at_develop.rs` | an answer that stands only at `develop`'s words |
| `record/owed/ruled.rs` | `--ruled-since`: the units an arbiter's ACCEPT closed, answered at a page queue's end |
| `record/modals.rs`, `modals/`, `item_relabel.rs` | `record modal-owed`: pop-ups, their Guesses filled from item tags, a split page, a label that moved |
| `record/triage.rs` | `make modal-triage` |
| `record/translation.rs`, `translation/answered.rs` | `make translation-owed` |
| `record/entry.rs` | `record entry-owed`: the pop-ups whose research section moved |
| `record/leaves.rs` | `record edit-route`, `moved-only`, `americanize` |
