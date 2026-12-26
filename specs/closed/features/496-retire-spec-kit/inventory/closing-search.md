# The closing searches over the whole tree

Load this file when: you ask what still names Spec Kit, the constitution or `.specify/` after feature 496, and why it was left (T24; plan
D9; spec SC-003, SC-005, SC-007, SC-008).

Made on 2026-12-25 by T24's light builder on `9fbae0eea6` (T29 landed), over the tracked files. "Live" is every tracked file outside
FR-005's records: `specs/`, `docs/records/`, `tests/hooks/fixtures/`, a decision's `history.md` and `measurements/`.

Counted again on 2026-12-26 on `8ef0c325cb`, before the three names were mended: the same 30 and 76 live lines. After it, 27 name Spec Kit.

## Lines found

Method: `git grep -Ii -E` for each pattern, lines counted, before this file was written.

| pattern | `specs/` | `docs/records/` | captured commands | `history.md`, `measurements/` | live |
|---|---|---|---|---|---|
| `spec[-_ ]?kit` | 1,461 | 447 | 5 | 41 | 30 |
| `constitution` | 4,550 | 69 | 42 | 33 | 76 |
| `principles? +` and a Roman numeral | 686 | 6 | 28 | 2 | 0 |
| a bracketed Roman numeral | 1,385 | 850 | 89 | 337 | 3,393 |

A second search for either name broken over two lines found none in a live file. No tracked file is named `constitution.md`.

## SC-007: the 30 live lines that name Spec Kit

- **Fixed in T24 (3)**: the scratch directory names `guard-speckit-reserved`, `guard-speckit-moves` and `guard-speckit-all-ticked` in
  `rust/guard/shared/records/src/features/tasks/tests.rs`.
- **The GM's quoted words (8)**, FR-005: `docs/gm-rulings/part-1.md`, `part-4.md` (two), `part-5.md`, `part-7.md`;
  `docs/process/efficiency-tooling/part-4.md`; `.claude/agents/record-format.md`; `docs/guidance/research/research-record-rules/part-3.md`.
- **Code that reads records written before the rename, with its tests (7)**, FR-011: `OLD_FEATURE_STEP` in `measure_where`'s
  `feature_report/tables.rs` and three tests of it; `speckit-todo` in `event_log_hooks/buckets.rs` and its test; the pattern in
  `records/src/features/work_type.rs`, which reads past tasks.
- **That pattern's description (1)**, FR-011 with it: the signs in `docs/process/question-lists/types.md`.
- **A dated record of a measurement (1)**: `docs/process/audits/measurement-doc-reading/part-1.md`, the claims as they were read.
- **Lines about the retirement itself (10)**: three files of `docs/process/RULES_KEPT_WITHOUT_CONSTITUTION/` (`CLAUDE.md`, `ident.json`
  twice, `why.md` twice), and the question lists that take feature 496 as an example (`changeover.md` four times, `shapes.md`). The spec names no
  exception for these. They are left because they say that the tool is gone: none sends a reader to it, or calls a thing of ours by its name.

## SC-003: the 76 live lines that say "constitution"

- **The decision `RULES_KEPT_WITHOUT_CONSTITUTION` (58)**: its own files, and its name where another file cites it. It says that no such
  document stands.
- **The GM's quoted words (3)**: `docs/gm-rulings/part-1.md` and `part-12.md`, `docs/process/efficiency-tooling/part-4.md`.
- **Where a rule came from (4)**: `why.md` of `DISAGREEING_DOCUMENTS_SETTLED` (two) and of `HISTORY_NEVER_REWRITTEN`, and that last
  sentence's copy in `docs/process/claims-blocks.json`. Each says what the document did while it stood; none cites it for a rule, so
  FR-005 has nothing to repoint.
- **Captured text a test reads (10)**: the seven files of `rust/gate/crates/land_carry/src/carry/fixtures/`, two lines of
  `rust/gate/crates/plan/src/plan/bundle/fixtures/451-t42.md`, and a commit's message in `queue`'s `policy/tests/on_main.rs`.
- **`RULE_WAS` (1)** in `rust/gate/crates/plan/src/plan/template.rs`, kept on purpose (T24's title): the open features still hold 188 plan
  stubs written with those words, which are known as stubs by it.

The bracketed numerals: 3,204 lines are Rust, and the other 189 are scripts, licenses, lists lettered (a) to (c), and the
sources' own numbering in the research. In Rust, each one of two letters or more, or a capital I, V or X, was read: all are names in code.
In the research, those of two letters or more were read; elsewhere all were. None is a principle's number.

## SC-005: no `.specify/`

- `git ls-files .specify .claude/skills` lists nothing. This tree and `/diagram` have no `.specify/`.
- The live lines that hold `.specify` are tests that nothing is made or read there, the log of past source reads and two research notes
  (`research/`), and a trial's sheet dated 2026-11-19. No tool reads the directory.
- Run in this tree: `make archive-find TERMS="kitchen knife"` finds its text under `/diagram/.tooling/source-archive/`, and `make
  open-features` lists the features. T20 ran the gate's first tier, a claim and a trial's start the same way on 2026-12-20 (its section, item 9).

## SC-008: the work goes on as before

- The open-feature list was byte for byte the same before and after the rename (T22's section, item 9, 2026-12-19). Today it gives 13
  open features, the 13 directories of `specs/open/features/`.
- `make done` is the landing lane's to run at each landing; T24 did not run it.
