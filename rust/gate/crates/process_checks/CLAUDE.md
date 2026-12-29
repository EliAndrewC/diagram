# `process_checks` - the process decisions' checks

Four checks over `docs/process/`, asked by name through the `checks` crate's command line (`karo-gate check <name>`). What a decision's
directory holds and how code cites it is `docs/process/process-idents.md`.

| open (under `src/checks/`) | when |
|---|---|
| `process_idents.rs` | `check process-idents`: its flags and the make target behind each |
| `process_idents/ident.rs`, `rules.rs`, `summary.rs`, `format.rs`, `settings.rs`, `measurement.rs`, `tested.rs`, `history.rs`, `capture.rs`, `exits.rs`, `criteria.rs`, `checklist.rs` | a decision's directory refused: its files and `ident.json`, its named rules, its one-line summary, the format standards, a setting's citation, a measured value, a test that names no rule, its history in parts, a task its history leaves out, a changed refusal, reviewer criteria, an untagged checklist |
| `process_idents/specs_alone.rs` | a change under `specs/` alone, a filing's: its ticked task lines judged and the tree not read |
| `process_idents/refs.rs`, `rewrite.rs`, `expand.rs`, `view.rs`, `history_gaps.rs`, `untested.rs` | `make process-refs`, `process-cite`, `process-rule`, `guards`, `process-history-gaps`, `process-untested-fold` |
| `process_idents/owed.rs`, `landed.rs` | `make process-owed`: when a decision is due to be measured again |
| `process_idents/looks.rs`, `looks/take.rs`, `looks/scatter.rs`, `looks/asking.rs` | `make process-looks`: the looks at a landed process change; what an agent is asked after them, a hand fix's rule and the day's question |
| `process_idents/review.rs`, `later.rs`, `replaced.rs`, `named.rs` | `make process-format-owed` and `process-format-bundle`; a later run's bundle; the decision and history a conversion replaced; the sources a history entry names |
| `process_idents/rule_history.rs` | `make rule-history`: the earlier attempts at a rule |
| `process_idents/past_cases.rs` | `make past-cases`: whether the changes to a rule say how many past cases they would have caught |
| `process_coverage.rs`, `process_coverage/` | the reviewer notes and their ledger, `docs/process/coverage.jsonl`: an item with no id or no row, or a row taken out |
| `process_self_assessment.rs`, `process_self_assessment/run.rs`, `run/` | `make self-assessment-check`; a run's record and bundles; a dispute (`dispute.rs`); a flaw planted to test the assessor (`seed.rs`) |
| `decision_quiz.rs`, `decision_quiz/` | `make decision-quiz`: [its own `CLAUDE.md`](src/checks/decision_quiz/CLAUDE.md) |

A citation is read by the `process_claims` crate's `process/cite.rs`; `process_idents/cite.rs` only names it here.
