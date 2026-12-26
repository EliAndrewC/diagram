A research-record check runs only where the words it reads changed, and the push refuses one left unanswered

**What is owed** (`make record-owed`)

- `words_compared`: a heading, block or note counts as changed when its words stand nowhere in the record at the merge base; a comment,
  tag, markup, re-wrap, move or merge owes nothing.
- `change_owes`: a new heading owes `intro-check`; a marked intro added or changed, `intro-check` and `record-format`, one removed,
  `intro-check` alone; a note, `source-reader`, `quote-check` and `record-format`; a block with notes, `quote-check` on each and
  `record-format`; an unmarked block, `quote-check`'s unfootnoted reading and `record-format`; a registry write-up,
  `source-applicability`; a translated pair, `translation-check`. A modal's checks are `MODAL_ENTRY_DRIFT_CHECKED`'s.
- `moved_link_owes`: a note whose link alone changed, since the merge base or since its answer, owes `quote-check`.
- `absence_note_unread`: a note saying "no publicly readable source" owes no `source-reader`.
- `listing_marks_answered`: the listing names each unit, why it is owed and the command for it, and marks the answered ones.

**What answers it**

- `answer_at_words_read`: `make record-checked CHECK= BUNDLE= RESULT=` answers a unit at the words its bundle held. With no bundle:
  `REASON="<why>"`, or `Q= NOTES=` for `source-reader`.
- `answer_stands`: an answer holds while what its check read of the note stands, though other words of the unit moved.
- `rerun_wording_held`: a check run again on text it had answered leaves that answer's wording standing: `make apply-edits` holds the
  re-run's wording EDITs and lists them in `noted.jsonl`; its factual ones apply. `RERUN_OK="<why>"` applies them all.
- `own_edits_settle`: a round's own EDITs, put in by `make apply-edits FROM=<reply>`, owe that round no other.
- `accepted_round_answers`: at a page queue's end, a unit whose round the arbiter accepted is answered.
- `foreign_build_reasked`: a landing asks again a unit answered by a tool built with uncommitted code not its own, some `source-reader` answers apart.

**What is refused**

- `push_refuses`: the push, and a hand-in not onto `staging`, refuse a unit with no answer at the content pushed.
  `RECORD_CHECKS_OK="<why>"` on the push, or on `make builder-done` for the hand-in, passes every unit.
- `answered_elsewhere_named`: the refusal says which units are answered at `develop`'s content alone, and names their question pages.
- `unowed_bundle_refused`: `make check-bundle` builds nothing for a check nothing owes. `NOT_OWED_OK="<why>"`; `NEW="<the claim>"` for a
  source read before its note.
- `owed_notes_only`: a `quote-check` bundle with no `NOTES=` holds the owed notes alone.
- `stale_tree_bundle_refused`: `make check-bundle` leaves no bundle where `develop` changed a file it holds since the tree's base and the
  tree's copy is not `develop`'s. No escape: run the merge the refusal prints, then ask again.
- `unowed_dispatch_refused`: a check its bundle's MANIFEST does not owe is not dispatched. `CHECK_NOT_OWED_OK="<why>"` in the prompt.
- `bundle_not_repository`: a check pointed at a file under `research/` is refused with the bundle's command. `CHECK_BUNDLE_OK="<why>"`
  in the prompt.
- `task_boxes`: a ticked task whose `research:` line says `physical`, about how a place was built, farmed or lived in, has its boxes ticked: the
  search pass, the reading of its sources, the finding recorded and cited, the quotations checked, the sources judged. No escape: do the step and tick it. While
  research is put off, `RESEARCH_WAITS_ON_SWITCH.boxes_answered` says what stands in place of a tick; where a check had nothing to read,
  `box_none_owed` does.
- `box_none_owed`: where the work gave a check nothing to read, its box stays unticked and is answered on itself, `- [ ] source-reader confirmed
  none owed: <why>`, all on one line; so for `quote-check confirmed` and `source-applicability confirmed`, never for the search pass or the recording. `make
  tick` and the scan take it; one with no reason of two words is an open box. A check that was owed is run, not answered.
