A map pop-up (modal) whose research moved is checked before the push, and its `Entry:` must lead somewhere

**When its research moves**

- `moved_modal_named`: a modal in the older form is named when the findings of a research section its `Entry:` names changed in the delta
  and its own explanation did not.
- `findings_compared`: for that form, a section's findings are its heading and the words of every block but its intro; a comment, markup
  or a re-wrap moves none.
- `explanation_compared`: for that form, the modal's explanation is its prose; an edit of its data tags alone, a re-pointed `Entry:` among
  them, does not clear it.
- `about_form_checks`: a modal in the About form owes `modal-research` in place of `entry-drift`, and an edit of its own text owes it
  `modal-form` too rather than clearing it.
- `moved_page_triaged`: where only a page the modal names moved, `make modal-triage` comes first; a modal its reply does not name is
  answered, a named one goes on to its checks. Bundled without it only by `REASON="<why>"` on `make modal-bundle`.
- `tool_clears_first`: before the triage's agent is asked, the tool clears a change that cannot alter what the modal states; a move or a
  merge of research text owes a modal nothing.
- `new_label_owes_form`: a GUESS, UNRESEARCHED, DEVIATION or CONVENTION item new or relabeled, in new words, on a drawing page the modal
  names, owes it `modal-form`, after the triage, unless its Guesses tab references the item.
- `agent_judges`: a modal in the older form is judged by the `entry-drift` agent, IN-STEP, DRIFTED or CANNOT-TELL, and what is
  DRIFTED is rewritten.
- `other_checks_no_answer`: a green `record-format` or `quote-check` answers for no modal.

**At the push**

- `page_check_reports`: `make page-check` prints the named modals and refuses nothing.
- `push_refuses`: the push refuses until each named modal is answered: judged and recorded with `make record-checked`,
  rewritten (the older form), or covered by a reason.
- `reason_covers_sweep`: `ENTRY_DRIFT_OK="<what moved, and why no modal is now wrong>"` on the push answers every modal unit of the
  delta at once; `make audit` lists it.

**The `Entry:` itself**

- `entry_resolves`: an `Entry:` naming no question, or one that is not there, is refused at the push (the second by
  `RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves` too). No escape: mend the tag.
- `silence_declared`: a section deliberately not written passes as `research/contents.json#<section> (no dedicated entry - recorded as
  silent)`, and `make audit` lists each.
- `selftest_first`: the push runs that check's self-test before the check, and refuses where it fails.

Cited nowhere: `page_check_reports`, which nothing keeps today, since `make page-check` prints no modal; S1386 is to mend it.
