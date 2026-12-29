# `rust/gate/crates/owed/` - which record and pop-up checks a change owes

The one answer to what is owed and what answered it.
Paths are under `src/`.

| file | look here when |
|---|---|
| `record/owed.rs`, `record/delta.rs` | `make record-owed`; what one run reads of the repository |
| `record/owed/answers.rs`, `reply.rs` | the answers kept under `<git common dir>/record-checks/`; a check agent's reply read; in `answers/`, `stored.rs` the store and whether an answer still stands, `bundled.rs` an answer given from a check bundle |
| `answer_code.rs` | the crates whose code can run in a record answer and in a claims answer, two tables held to the manifests |
| `record/owed/at_develop.rs` | an answer that stands only at `develop`'s words |
| `record/owed/ruled.rs` | `--ruled-since`: the units an arbiter's ACCEPT closed, answered at a page queue's end |
| `record/modals.rs`, `modals/`, `item_relabel.rs` | `record modal-owed`: pop-ups, their Guesses filled from item tags, a split page, a label that moved |
| `record/triage.rs` | `make modal-triage` |
| `record/translation.rs`, `translation/answered.rs` | `make translation-owed` |
| `record/history.rs` | the commits that touched some files, in one walk |
| `record/leaves.rs` | `record edit-route`, `moved-only`, `americanize` |
