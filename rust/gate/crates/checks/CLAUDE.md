# `checks` - `l7r-gate check <name>`

`src/checks.rs` hands each name to its module. Most names are their file's: `check md-size` is `checks/md_size.rs`, which opens with what
the check refuses and why. The names that are not: `needs` is answered in `checks.rs` itself; `entry-headings` is the `registry` crate's
`headings.rs`; `process-idents`, `process-coverage`, `process-self-assessment` and `decision-quiz` are the
[`process_checks`](../process_checks/CLAUDE.md) crate's; any other name is this project's own, a line of `.settings/project/checks.toml` started
from [`rust/maps/checks`](../../../maps/checks/CLAUDE.md).

What is not told by a file's name:

| open (under `src/checks/`) | when |
|---|---|
| `spec_lint.rs` | a spec or task file refused: its thirteen checks are numbered at the top; check 5 is `spec_figures.rs`, 9 `spec_lint/plan_twice.rs`, 11 `spec_lint/appended.rs` |
| `spec_paths.rs` | a new reference to a feature or a task by its path refused at the push: what it reads, and what is left as written |
| `md_size.rs` | a `.md` refused as too long: a file's own cap is a row of `rust/gate/crates/checks/md-size-baseline.jsonl`, a file that rolls into parts one of `rust/gate/crates/checks/md-rolling.jsonl` |
| `measurement_doc.rs` | a new make target refused: it must be named in `docs/process/measurement.md`, or ruled out in `.tooling/logs/measurement-ruled-out.jsonl` |
| `make_lists.rs` | a new make target or recipe command refused for having no line in its list |
| `gm_attributions.rs` | a line that names a ruling of the GM's and does not point at the record of his words |
| `audit_register.rs`, `audit_register/` | a new mechanism or measurement refused for having no audit entry or decision |
| `builder_steps.rs`, `builder_steps/` | a promotion refused for a step every builder pays for, or the day's costs of those steps |
| `ledger_readers.rs` | a push refused for a source that reads the review ledger and has no line in `rust/gate/crates/checks/ledger-readers.jsonl` |
| `tool-registry.json` | the tools that record their runs; a new one is listed here |
| `main_refs.rs` | a source of the gate, the guard or the scripts that names main to git with no `NAMES MAIN: <why>` comment above it: work is compared with `develop` (`l7r_os::work_base`) |
| `marks.rs` | a reason kept as a comment at the code it speaks of: what lines a mark covers; `main_refs.rs` and `documents/escape_records.rs` read them |
| `file_scale.rs` | a source file past the 1,000-line bar |
| `guard_deps.rs`, `guard_deps/` | a manifest that builds on the guard; a library compiled with two sets of features |
| `question_size.rs`, `question_size/` | a research page past its size cap, a page's own limit, an edit for size that changed a claim |
| `run_plausible.rs` | a green run refused as too fast to have done the work |
| `documents.rs`, `documents/` | tests over the real tree, no command: the agent files, the `CLAUDE.md` quotes, the links between documents, a ticked task's research boxes |

A new check: its module, its arm in `checks.rs`, and its caller (`make quick`, `scripts/gates/static-run.sh` or the push). A test that reads
the real tree is named in `readers` in `Cargo.toml`.
