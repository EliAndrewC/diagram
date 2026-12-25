# The search at the constitution's deletion

Load this file when: you ask what still names the constitution after it was deleted (feature 496 T14; plan D5; spec SC-003, SC-004), or
you run the closing search of T24.

Made on 2026-12-20 by T14's builder, over every tracked file of the tree with `.specify/memory/` deleted.

## Before the deletion

- **Rules added since the units read the file** (`5d9037d897`): none. One was restated, Principle X clause 4 and its echo in the
  Development Workflow (494 T94, `4af44a3e06`, version 2.40.0); rows DW-10, X-04a and X-04b say so. The rest of the difference is moved
  paths, the version line and the change log. Method: a diff of the text from the title on, `5d9037d897` against the tree's base.
- **The wanted rows in their homes** (SC-004): 213 rows, the 210 the list counts and the 3 T08 moved to `wanted`. Each carries its
  placement by T09, T10, T11 or T14. Each file and heading a row names was searched for; `docs/process/spec-kit-and-reviews` in a row is
  `docs/process/feature-work` since T13. What the document homes lost between T11 (`7dad9b153a`) and the deletion was read: citations,
  moved paths and rewordings, and no rule but the one restated above.

## The search

Three forms, each in any case: the word "constitution"; "principle" or "principles" before a Roman numeral; a bracket that opens with a
Roman numeral. Lines found, by where they stand:

| where | constitution | principle and numeral | bracketed numeral | what it is |
|---|---|---|---|---|
| `specs/` | 5,834 | 770 | 623 | FR-005: records of past work (before this file was written) |
| `docs/records/` | 81 | 8 | 401 | FR-005: records |
| `tests/hooks/fixtures/` | 42 | 30 | 63 | FR-005: captured commands |
| a decision's `history.md` and `measurements/` | 6 | 4 | 24 | FR-005: records |
| `.specify/` and the `speckit-` skills | 61 | 3 | 0 | files T16 deletes, named below |
| everything else | 17 | 4 | 2,898 | named below |

**The 17 lines that say "constitution"**:

- The GM's quoted words (4): `docs/gm-rulings/part-1.md`, `docs/gm-rulings/part-12.md`, `docs/guidance/engine/placement/part-3.md`,
  `docs/process/efficiency-tooling/part-4.md`.
- Captured text a test reads, as it stood when captured (10): the three files of `rust/gate/crates/land/src/land/carry/fixtures/t134-tasks/`,
  the four of `t240-tasks/` beside it, two lines of `rust/gate/crates/plan/src/plan/bundle/fixtures/451-t42.md`, and a commit's message in
  `rust/guard/shared/queue/src/builder_queue/policy/tests/on_main.rs`.
- Kept for FR-012 (3): `RULE_WAS`, its comment and its test in `rust/gate/crates/plan/src/plan/template.rs`, by which a plan stub written
  before T12 is still known as a stub. The open plans hold 416 such stubs (`git grep`, 2026-12-20); read as written sections, they would
  stop `make task-withdraw` and the tick of a task built inside another. T24 deletes it if no plan holds one by then.

**The 4 of "principle"**: the last of those comments again, and three where "principle" is the ordinary word and the numeral the start of
the next one or the pronoun I (`docs/gm-rulings/part-6.md` twice, a note of `research/questions/0298-*`).

**The 2,898 bracketed ones** are none of them this document's: 2,835 are Rust code, such as `Some(v)`, none with a numeral of two letters
or more. The other 63 were read: code and formulas such as `(x, y)`, the license's and a guide's own numbered clauses, and the columns
and parts of sources the research cites.

**The files T16 deletes that name it** (14): the `SKILL.md` of `speckit-analyze`, `speckit-constitution`, `speckit-implement`,
`speckit-plan` and `speckit-specify`; `.specify/extensions.yml`; `README.md`, `config-template.yml`, `extension.yml` and `git-config.yml` of
`.specify/extensions/git/`; `claude.manifest.json` and `speckit.manifest.json` of `.specify/integrations/`; `constitution-template.md` and
`tasks-template.md` of `.specify/templates/`.
