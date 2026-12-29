# Process idents: naming a process decision and citing it

Load this file when: you write or change a setting, a check, a checklist or an agent file that a process decision governs; you
write an ident's directory under `docs/process/`; or `karo-gate check process-idents` or `make process-owed` names something.

Feature 479 (spec FR-007 to FR-012, FR-018, FR-019; plan D8 to D12, D16). A process decision is a choice about how the project's
work is done - how many builders run at once, when a review is asked, what a check refuses, how a map is drawn - as distinct from
what the history was, which is the research record's.
Each such decision has a stable name, its IDENT, and a directory of files with predictable names. Code cites the name; a checker
says when a citation is dangling, a directory incomplete, or a decision due to be measured again.

<!-- PROCESS: MAP_DECISIONS_MARKED_APART.about_maps_marked, MAP_DECISIONS_MARKED_APART.unmarked_is_tooling, MAP_DECISIONS_MARKED_APART.marked_stay_behind, MAP_DECISIONS_MARKED_APART.mark_alone_places -->
**Decisions about maps.** A decision about the maps, the research record or the checks of either carries `"about": "maps"` in its
`ident.json` (503 FR-019, F532.T01); one without the field is about the tooling. When the tooling moves to a repository of its own, the
marked ones stay behind with the maps, and `make split-count` reads a decision's side from the mark alone.

<!-- PROCESS: RULES_KEPT_WITHOUT_CONSTITUTION.no_constitution_file -->
<!-- PROCESS: DISAGREEING_DOCUMENTS_SETTLED.gm_words_first, DISAGREEING_DOCUMENTS_SETTLED.owning_decision_next, DISAGREEING_DOCUMENTS_SETTLED.wrong_one_corrected -->
**Which document wins.** Where two live documents disagree, the GM's latest words win, then the process decision that owns the rule:
the decisions are, in the GM's words (2026-12-18, `F496/request.md`), "the canonical place for all of that".
The document found wrong is corrected.

## Parts

This file is split by its own headings into 2 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](process-idents/part-1.md): The rule (plan D15, D5; "Process idents" in `docs/instructions/main-session.md` points here); The ident names the decision, not its outcome; The ident's form (plan D8); The citation, in each kind of file (plan D9); Checklists (plan D15); The directory and its files (plan D10); `ident.json`; The self-assessment checklist (plan D19); A reviewer criterion and the reviewer it goes to (479 T11; spec FR-020, SC-013; plan D17)
- [part-2.md](process-idents/part-2.md): A self-assessment run (plan D20); The checker and what is owed; Settings and their baseline (plan D13, feature 479 T06); Process claims: is the citing code still what the decision says? (plan D14, feature 479 T15); Where the idents come from
