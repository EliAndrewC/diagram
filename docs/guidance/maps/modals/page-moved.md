# What a modal owes when its research page moves

**Load this file when:** a research page or a drawing page a modal names has changed, or `make record-owed` names a modal. Part of `docs/guidance/maps/modals.md`, whose numbering it keeps.

## When a research page a modal was written FROM changes (GM 2026-09-12, feature 234; feature 319)

A modal's text is its FILE (`l7r/diagram/interactive/assets/modals/<hamlet|sheet|choice>/<slug>.md`), written FROM the
research questions its `Entry:` names. Nothing used to notice when such a page's words moved underneath it; the GM, told to
update the pigsty write-up, asked *"if I hadn't said that ... then would you have done it?"*

<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.about_form_checks -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.new_label_owes_form -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.push_refuses -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.reason_covers_sweep -->
**What is owed.** `make record-owed` names it: a modal whose `Entry:` page changed its words (the intro aside), or whose own
About, Guesses or `Entry:` text changed, owes `modal-form` and the three `modal-research` answers (`rust/gate/crates/owed/src/record/modals.rs`,
folded into `make record-owed`). A labeled item new or relabeled (GUESS, UNRESEARCHED, DEVIATION or CONVENTION), in new words, on a
drawing page a modal's `Drawing:` names, that its Guesses tab does not reference as `{NNNN#<id>}`, owes its `modal-form` too, triaged
first (`make modal-triage`, rule (D)); the form bundle shows the item in `drawing-items.md` (`modals/labeled.rs`, 451 T226: a moved
drawing page otherwise owes only `modal-depiction`, whose contract is the Depiction tab, so a new guess the map draws reached no
check of the Guesses tab). Answer them with `make modal-bundle KIND=<key> FOR=modal-research` (or `FOR=modal-form`),
the dispatch, then `make record-checked`. **The push REFUSES** (`scripts/gates/entry-gate.sh`, the record gate) until every owed unit
is answered, or discharged with `RECORD_CHECKS_OK="<why>"`, which goes to `.git/l7r-records/bypass-log/` and `make audit`. A modal still
in the old form owes `entry-drift` instead (`l7r-gate record entry-owed`, `rust/gate/crates/owed/src/record/entry.rs`), which `ENTRY_DRIFT_OK="<what moved, and why no modal
is now wrong>"` discharges. It is enforced on the GM's ruling, `specs/234-entry-owed-when-the-record-moves/request.md`, "The GM's request, as written". No mechanical key separates "this page now says something different" from "this page was
maintained" - that is a judgment about meaning, so the session supplies it in writing.

<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.other_checks_no_answer -->
**`record-format` and `quote-check` are NOT this check.** They read a research page, never a modal, so a green pass from
either says nothing about any modal.

<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.entry_resolves -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.silence_declared -->
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable -->
**A renamed question owes its inbound links:** `l7r-gate check entry-headings` (`rust/gate/crates/registry/src/headings.rs`) fails the gate and the push when a modal's
`Entry:` resolves to no question (`make fragment-move` renames one with every pointer to it). A question deliberately not
written is named in the declared form `research/contents.json#<section> (no dedicated entry - recorded as silent)`, which `make audit`
enumerates.
