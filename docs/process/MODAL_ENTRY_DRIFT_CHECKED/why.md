What a modal says is written from the research sections its `Entry:` names. When a section's findings changed, nothing noticed that the
modal still said the old thing: the page's own checks pass, the modal's words are unchanged, and only the two together are wrong. A
session told to update one modal would not have looked at the others.

**`moved_modal_named`** - It reads the working tree against the merge base with `develop`, or against the base a hand-in names, so
that a hand-in answers for its own work and not for the batches staged below it. The unit is the section, since a large page is edited
often and most of its modals do not rest on the edited part. A modal or a page new in the delta is not named, and neither is a deleted
page: there is no earlier text to have drifted from. A page renumbered by `make fragment-move` is compared with the one it was. It sees
movement alone, so a section and a modal wrong in the same way are never named; that limit is accepted, since no script can compare the
record with the drawing.

**`findings_compared`** - It is nearly as wide as any change of words, on purpose. Whether a page now says something different or was only
maintained is a judgment about meaning, and no narrower key tells them apart. The intro is left out because it says why the question is
asked and holds no finding a modal could be written from.

**`explanation_compared`** - The data tags are the ones the registry's `DATA_TAGS` lists. Were they counted, a corrected pointer would
silence the check while the words a reader sees stood unchanged.

**`about_form_checks`** - A modal is in the About form when it holds `About:` and `Guesses:` text; any other is in the older form. A modal
in the About form is held to its pages, to its form, to the exact set of its references and to what it leaves unanswered. There an edit of
the modal's own text clears nothing, because the new words need checking as much as the old. Every modal file is in the About form today,
so `moved_modal_named` and `agent_judges` bear on a modal only if one is written in the older form again. A moved unit of an About-form
modal is discharged at the push by `RECORD_CHECKS_OK`, which is `RECORD_CHECKS_OWED_BY_WORDS`'s
(`docs/process/RECORD_CHECKS_OWED_BY_WORDS/`), as is everything the push asks beside the modals. It is for words that moved where
no check is owed: the gate asks its reason to say what moved and why no check is owed. A move of every record file, which
changes no finding, is one such case.

**`moved_page_triaged`** - Most edits of a page do not bear on most of the modals that name it, so the triage reads the changed blocks
against each modal once. It stops at a modal whose own words changed: that one owes its checks outright, since the question is then the
modal's text and not the page's. A changed block sends on only the checks that read its page, the question page's to `modal-research` and
the drawing page's to `modal-depiction`; a line naming no page sends on both, so that a doubt ends in a check. Without a triage `make
modal-bundle` refuses, naming `make modal-triage`; `REASON=` is for a check the GM asked for, or a backfill.

**`tool_clears_first`** - An agent is not needed to see that a comment, markup, a link or a footnote marker states nothing. What is left
goes on only where a note the modal's `Sources:` names has left the page, where the modal repeats words that a removed or rewritten
sentence changed, or where a new sentence repeats three words in a row naming the modal's own subject (`SUBJECT_WORDS`, 3: replayed over a
landing, it sends on 18 of the 167 pairs the tool had cleared). A split is a move: with the pointer it leaves on the old page (`<a
class="moved">`) a reader still reaches the text, so nothing is owed, and a later edit of the block on its new page is. The code falls
short of the rule where a block moved with no pointer: it counts that block as removed. A reworded quotation is a changed statement and is
never cleared as markup is.

**`new_label_owes_form`** - A figure the map draws as a guess belongs on the Guesses tab, and `modal-form` is the check that reads that
tab. The rule was asked for GUESS and DEVIATION items; its reach to UNRESEARCHED and CONVENTION is unexplained. A label put on words
already there owes nothing, for the reader is told nothing new, and neither does an item the Guesses tab references, because that bullet
is filled from the item. An attested item is outside it: it is no guess.

**`agent_judges`** - A script can say that the words moved, not that the modal is now wrong. The agent reads and never edits, so that the
check is not its own author. A CANNOT-TELL is an answer: the session settles it.

**`other_checks_no_answer`** - Both read a research page and never open a modal.

**`page_check_reports`** - A session in the middle of its edit has not finished what the report is about, so it is told there and stopped
only at the push. The code falls short: `make page-check` now writes its two stamps and prints no modal. Until that is mended, `make
record-owed` gives the list, and `l7r-gate record entry-owed` the older form's.

**`push_refuses`** - It asks that each modal was answered, never that the answer was good, which a script cannot judge. An answer stands
for the words it was given on: a later edit of them owes it again. The older form's unit also goes when the modal's prose is rewritten.
The push is where it stands because a research-only change runs no gate.

**`reason_covers_sweep`** - It is for upkeep: a sweep over the record's pages moves the words under dozens of modals and changes no
finding, and one written sentence answers it better than a dispatch for each. It leaves every other check of the delta owed. The code
falls short: it answers only `entry-drift` units, and not an About-form modal's. A reason needs at least two words and at least eight
characters, and one short of either is refused: `GUARD_ESCAPE_STATES_REASON`'s floor for every guard's escape, a ruling, not measured.

**`entry_resolves`** - An `Entry:` that leads nowhere is never right, so unlike a moved section it needs no judgment and has no escape. It
also shows nowhere else: the page draws an empty reference list and gives no error. The check looks up each question's file too, beside
the pointer check, which passes a name with no four-digit number. It covers the hamlet's kinds and the
building maps', the latter named `sheet/<slug>` because four keys are in both. It stops at whether the question exists; whether it is the
right one is `modal-research`'s to say. `make fragment-move` renames a question together with the tags that name it.

**`silence_declared`** - It is recognized by those words and never by a pointer failing to match, so that a broken pointer cannot pass as
a silence.

**`selftest_first`** - A check that has stopped matching passes everything, and on a research-only push nothing else would show it. The
self-test covers the `Entry:` check alone; a failure means the check itself is broken, and it is mended before the push, with no escape.
