# Which record check is owed, and when it is answered

**Load this file when:** a change to the record is about to be pushed and you need to know which checks it owes, how to
record a check's answer, or why the push refused it (`entry-gate.sh`, `claims-gate.sh`).

How a check is dispatched (on a bundle, `make check-bundle`) is in [`editing-the-record.md`](editing-the-record.md), "Checking"; why each rule
holds is in [`../docs/guidance/research/research-record-rules.md`](../docs/guidance/research/research-record-rules.md).

## Owed by the words that changed (GM 2026-10-02, feature 311)

<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.words_compared -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.change_owes -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.push_refuses -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.unowed_bundle_refused -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.owed_notes_only -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.unowed_dispatch_refused -->
A check is owed only where the words it reads changed - *"it would be a waste of time and tokens for us to add the kind of
paragraph that I just explained and then rerun all of the other subagent checks"* - and owed means it runs: *"not just do
the correct thing, to kind of enforce us doing the correct thing."* So `make record-owed` names every unit a delta owes,
against main:

| what changed | owes |
|---|---|
| a question's heading | `intro-check` |
| its intro | `intro-check`, `record-format` |
| a note | `source-reader`, `quote-check` on it, `record-format` |
| a reworded block carrying notes | `quote-check` on those notes |
| new unmarked prose | `quote-check`'s unfootnoted reading |
| a registry write-up | `source-applicability` |
| a translated pair | `translation-check` (`make translation-owed`) |
| a question page a modal names under `Entry:` | `modal-research`, after `make modal-triage` (below) |
| a labeled item (GUESS, UNRESEARCHED, DEVIATION, CONVENTION) new or relabeled, in new words, on a drawing page a pop-up's `Drawing:` names, that its Guesses tab does not reference | that pop-up's `modal-form`, after `make modal-triage` (its rule (D)); the form bundle's `drawing-items.md` shows the item (451 T226) |

Only WORDS count: a comment, a tag marker, markup or a re-wrap owes nothing, and a move or a merge owes nothing either.
`make check-bundle` refuses a bundle for a check nothing owes, and holds a `quote-check` to the owed notes; the dispatch
hook refuses a check its bundle's MANIFEST does not owe. When a check returns: `make record-checked CHECK=<check>
BUNDLE=<dir> RESULT="<counts>"`. The push (`scripts/gates/entry-gate.sh`) refuses a unit with no answer at the content pushed. A
fix that applies a check's findings is owed its second round; a `NOT_OWED_OK`, `CHECK_NOT_OWED_OK`, `RECORD_CHECKS_OK` or
`REASON=` goes to the audit with its reason.

## A question's findings changing owes the CODE's claims too (feature 316)

<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.owed_refused -->
<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.recheck_scoped -->
The engine and the procedures for building and compound maps cite the record claim by claim (`Research:` docstring lines, `<!-- Research: ... -->`
in a procedure). `make claims-owed` names every claim whose cited question's findings (its words less its intro) moved,
and the push (`scripts/gates/claims-gate.sh`) refuses it until `impl-drift` has judged it (`make claims-bundle`, then `make
claims-checked`); a page edit re-owes only the claims resting on the blocks it changed, the rest go through one `make
claims-triage` (feature 318). `make claims-report` lists every claim out of step and every UNRESEARCHED decision - the open
research on the code's side.

## A finding is checked against the code before its feature closes (GM 2026-10-10, feature 378)

<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.closes_checked -->
A `research record` feature that changes a question's findings has a task, after the research, to look up whether the code conforms. Where code decides
what the question decides, its `Research:` claim cites the question's findings page (a drawing-page pointer alone is
not re-owed by a changed finding) - added if missing - and `impl-drift` records the
verdict (`make claims-owed`, `claims-bundle`, `claims-checked`). Where no code implements it yet, the feature's
`implementation-check.md` says `- NNNN: no code implements it - <why>; searched: <what>` (only where no code decides it). A DRIFTED verdict is the result the GM asked to see
in `make claims-report`; it names its fix, `fix: claim` or `fix: code`, and its effect. A claim the code does not literally
match, where the behavior is fine (nothing a reader of the map would see, no finding contradicted), is fixed by RESTATING THE
CLAIM, never the code (`docs/process/feature-work/part-2.md`, GM 2026-11-19); a `fix: code` drift is a defect, fixed
where the feature's spec asks or as that file says. `make impl-check F=<n>` lists what is
owed, and a feature of this type closes once it reports nothing missing or an open standalone task holds what is (`FILE=1` files it).

## When a section a modal was written FROM moves (GM 2026-09-12, feature 234)

<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.push_refuses -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.other_checks_no_answer -->
The operative rule - what the push owes and how each pair is answered - is
[`map-data/interactive/modals/page-moved.md`](../map-data/interactive/modals/page-moved.md). `record-format` and
`quote-check` are NOT that check: neither opens a modal.
