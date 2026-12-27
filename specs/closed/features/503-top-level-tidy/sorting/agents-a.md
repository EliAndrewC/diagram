# The agents on the research record and the pop-ups, audited (T20)

Each agent of T20: what starts it, when it last started, the verdict, and the process decisions its file now names. Read on 2026-12-22 at
1eb44ae854.

**Last started** is the latest start in the dispatch log (`<git common dir>/l7r-events-dispatches/`, which begins 2026-11-21); the
transcripts' agent records gave a later day for `claims-triage`. Where the log has none, it is the latest row of
`docs/records/review-ledger/`. **Starts** counts the dispatch log alone.

| agent | started by | last started | starts | verdict | decisions named |
|---|---|---|---|---|---|
| `modal-research` | `make record-owed` names a pop-up whose words or research page changed | 2026-11-25 | 112 | kept: map work is quiet, its occasion stands | `RECORD_CHECKS_OWED_BY_WORDS`, `MODAL_ENTRY_DRIFT_CHECKED` |
| `modal-form` | the same, and a new labeled item on a drawing page | 2026-12-02 | 119 | kept, as above | `RECORD_CHECKS_OWED_BY_WORDS`, `MODAL_ENTRY_DRIFT_CHECKED` |
| `modal-depiction` | `make record-owed` names a pop-up whose Depiction or drawing page changed | 2026-12-02 | 128 | kept, as above | `RECORD_CHECKS_OWED_BY_WORDS` |
| `modal-triage` | `make modal-triage`, where only a page a pop-up reads moved | 2026-12-02 | 91 | kept, as above | `MODAL_ENTRY_DRIFT_CHECKED` |
| `quote-check` | `make record-owed` names a note or a block | 2026-12-22 | 397 | kept, in use | `RECORD_CHECKS_OWED_BY_WORDS`, `ARCHIVE_READ_BEFORE_WEB` |
| `record-format` | `make record-owed` names a question whose words changed | 2026-12-22 | 449 | kept, in use | `RECORD_CHECKS_OWED_BY_WORDS` |
| `record-style` | the session, on a section restyled to `research/STYLE.md` (`research/CLAUDE.md`, "How a section reads"); no tool names it owed | 2026-10-01 | 0 | kept: the occasion stands, though nothing asks for it | `CHECKS_DECIDE_THEN_FREEZE` |
| `source-reader` | `make record-owed` names a note, or a claim declared `NEW=` | 2026-12-22 | 630 | kept, in use | `RECORD_CHECKS_OWED_BY_WORDS`, `ARCHIVE_READ_BEFORE_WEB` |
| `source-applicability` | `make record-owed` names a write-up, or a source's numbers are about to be used | 2026-12-22 | 342 | kept, in use | `RECORD_CHECKS_OWED_BY_WORDS` |
| `source-filter` | the session, on a bundle of `make uncited DO=bundle` | 2026-10-10 | 0 | kept: pages read and not cited still arise; its text needed no change | none exists |
| `research-pass` | the session, on a research question, while the `research` switch is open (it is) | 2026-12-22 | 72 | kept, in use | `ARCHIVE_READ_BEFORE_WEB` |
| `intro-check` | `make record-owed` names a question new, or its heading or intro changed | 2026-12-22 | 16 | kept, in use | `RECORD_CHECKS_OWED_BY_WORDS`, `CHECKS_DECIDE_THEN_FREEZE` |
| `entry-drift` | nothing: `make record-owed` leaves out every pop-up in the `About:` form, and all 299 pop-up files are in it | 2026-10-11 | 0 | **its occasion is gone**: for T72 to delete; its file says so meanwhile | `MODAL_ENTRY_DRIFT_CHECKED` |
| `translation-check` | `make record-owed` or `make translation-owed` names a translated quotation | 2026-12-22 | 196 | kept, in use | `RECORD_CHECKS_OWED_BY_WORDS`, `CHECKS_DECIDE_THEN_FREEZE` |
| `claims-triage` | `make claims-triage`, with `KIND=process` or without | 2026-12-22 | 78 | kept, in use; its text needed no correction | `RESEARCH_CLAIMS_CHECKED` |

Every `make` target the fifteen files name is in the Makefile. None of them says "Mode A" or "Mode B".

## What was false in the texts, and is corrected

- `quote-check`, `record-format`, `source-reader`: said the session puts the mechanical report in the prompt. It is in the bundle
  (`quote-verbatim.txt`, `prepass.txt`, `pages/MANIFEST.txt`).
- `quote-check`: told to grep the source archive, with no Grep among its tools. It now says what happens: the first fetch of an archived page
  is refused with the path of its saved text, which it reads. `source-applicability` was told to grep its saved pages, with no Grep either.
- `record-format`: sent to `ls` the glossary, with no shell; gave the index as 22 KB to read whole (it is 124 KB) and the terms as 720 and
  2,202 (there are 2,987); named `glossary.py`, `SOURCES.html` and the untracked `glossary.js`.
- `record-style`: said it is handed the section's notes (only a merge's bundle holds them), and left out four lists of its prepass.
- `source-reader`: told both to open nothing outside the bundle and to open paths in a clone.
- `research-pass`: put China's premodern cut-off at 1912. The record's rule is about 1895 (`docs/guidance/research/source-tags.md`).
- `modal-triage`: its rule has four parts, (A)-(D), and was called (A)-(C); M8 stands in `modals/about.md`; `needed.md` had no path.
- `modal-form`: said M1-M13 stand in `modals.md`; M5-M8 and M10 are in `modals/about.md`.
- `entry-drift`: said `make page-check` names its pairs. That command now writes two stamps.

## Left for other tasks

- **T72**, deleting `entry-drift`. What names it as a name in code: `agent_models.rs`, `agent_waves.rs`, `bundle/check.rs`, `bundle/owed.rs`,
  `owed.rs`, `owed/answers.rs`, `where_time.rs`, `feature_report/tables.rs`, `workflow_hooks.rs`, `rounds.rs`, `reply.rs` (a test that its
  file names `EDIT: none`), `event_log_hooks.rs`, `ledger.rs` and `check_bundle_hooks.rs`. Beside them: the `entry-owed` command
  (`owed/src/record/entry.rs`), `ENTRY_DRIFT_OK` in `scripts/gates/entry-gate.sh`, `scripts/container/append-system-prompt.md`, the
  Makefile's help, `research/record-checks.md`, `research/editing-the-record.md` and `docs/guidance/maps/modals/page-moved.md`.
  `MODAL_ENTRY_DRIFT_CHECKED` still names it as its check, though `modal-form` and `modal-research` do that work now.
- **T80**, the pop-up rules the three modal agents carry copies of: M22 names `interactive/conditions.py`, which is gone, and M20 says
  "docstring" where a pop-up is a file.
