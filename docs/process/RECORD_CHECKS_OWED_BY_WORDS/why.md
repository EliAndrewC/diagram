The record holds thousands of pages and sources. If any edit re-ran every check, a formatting tweak would cost a sweep of agents and find
nothing; if nothing named what was owed, `quote-check` and `record-format` ran only when a session remembered them. So one command names
the checks from the words that changed, and it is held both ways: a check owed cannot be skipped, and one not owed cannot be spent.

**`words_compared`** - Every check here judges words, so what leaves the words alone cannot change a verdict. Looking for them in the
whole record, and not on the same page, is what lets a renumbered or merged question owe nothing. The base is the merge base with `main`,
or at a hand-in the commit the work was applied to, so that a builder is not asked for another's edits. A deleted note owes nothing
itself: the block that lost its mark has changed, and owes. There is no escape; a sweep that moves words is answered or takes
`push_refuses`'s.

**`change_owes`** - Each check is owed by what it reads.

- `intro-check` asks why a question is in the record, which turns on its subject, and a heading or an intro changes that. It is owed on
  research pages alone, a drawing page being read for context.
- An intro cites nothing, so it owes no check that reads a source.
- An opening paragraph with no intro mark is an unmarked block, and owes what one does.
- A reworded block re-asks `quote-check` though its notes stand, since a faithful quotation can stop supporting a reworded claim.
- `record-style` is owed by the sweep that declares it, and a source whose numbers are about to reach a map by that map's task, so the
  command names neither.

An intro removed with nothing in its place is asked for `intro-check` alone. The code falls short here: `record-format` was decided for it too.

**`moved_link_owes`** - A note's words leave out its markup, so a link re-pointed to another page would owe nothing, though whether the
note's page can be read is judged on the page it opens. Only that note's link is read. An answer keeps each link with the words it was read
beside, so a note checked on a branch is owed again when its link then moves, and not when it returns to a page read beside the same words.
An answer older than the links kept stands: it cannot say which page was read.

**`absence_note_unread`** - Such a note cites no page, so a reader has nothing to open. What it defers to is its sibling notes, each owed
and read on its own words. It still owes `quote-check` and `record-format`.
It is known by those exact words.

**`listing_marks_answered`** - A listing of everything owed does not by itself say what is left to do, so an answered unit says so,
`UNANSWERED=1` leaves it out, and `BETWEEN="<a> <b>"` marks two commits' units the same way. The last line repeats the count and the
pop-ups owed, since a long listing is read by its tail.

**`answer_at_words_read`** - The fingerprint kept is the bundle's, taken when it was built: an edit made while the check ran was not
judged. That is why an answer with no bundle needs a reason, which goes to the bypass records. A `source-reader` is the exception because
it reads a source before the note exists, when no question's bundle can carry it. Refused for want of a bundle: name the one the check
read. Applying a check's findings changes the words, so the unit is owed its second round, but for `own_edits_settle`. Answers are kept in
the shared git directory, where every tree reads them.

**`answer_stands`** - A unit's words are wider than what its check judged. It covers two checks and stops there, for these are the two
seen to repeat; no source weighs the others.

- `source-reader`: the pages and passages. A note re-worded in English is not read again, nor one that gained only passages the reader
  itself quoted, on pages it had read, once `quote-check` has answered it.
- `quote-check`: the note and the sentences carrying its mark. Another sentence of the block may change.
  Of the note's own words, another check's fix may change those `QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim` leaves out.

**`rerun_wording_held`** - A re-run's new wording finding is on text an earlier answer let stand, and applying it in the middle of a landing
owes the checks after it again. A fact found wrong is wrong whenever it is found, so it applies. It covers a pop-up's units and a
question's `record-format` and `intro-check`: an EDIT of `quote-check` or `translation-check` mends a fact, and so applies, and one to a source
write-up belongs to no question. It holds only where every check of the reply is a re-run at the text as it stands; the
same bundle recorded twice is no re-run. A held EDIT is fixed as a task of its own; the escape is for one wanted now, and is logged.

**`own_edits_settle`** - A further round would re-read the check's own wording. It reaches an EDIT applied by hand word for word, once the
same command is given the reply. A hand edit that departs from the EDIT owes its unit again. A wording EDIT, or one that swaps a punctuation
mark for its variant, settles the other checks' answers too, because no fact moved; a factual one owes them. A pop-up is the exception: its
checks run in the order `modal-form`, `modal-research`, `modal-depiction`, and those before the round's settle under any of its EDITs, if
answered at the words before. Run together, each check's applied EDITs had made the other two owed again. A check after the round's stays
owed, unless wording EDITs alone moved it and it was answered at the words before. A `record-format` round stays owed where the EDIT brings
in a word it never ruled on; no source gives the reason. A note's `quote-check` under another check's fix is
`QUOTE_CHECK_SETTLED_BY_OTHER_FIX`'s (`docs/process/QUOTE_CHECK_SETTLED_BY_OTHER_FIX/`).

**`accepted_round_answers`** - An accepted round has no reply to record, so its units stood owed and the next batch was refused for them.
Only an ACCEPT answers. It answers what the ruled round had read, at the words standing when it
was ruled; a unit edited since, or that no round read, stays owed and is named. The round is the last group of dispatches no more than 600
seconds apart (a GUESS). A ruling outside a page queue is recorded by hand, `REASON="ask:<key>"`: the units the
rule was made for were two queues', and no source weighs the others.

**`foreign_build_reasked`** - The tool is built from a working tree, so it can hold another builder's unfinished code, and its answer is
then not this landing's. It counts only code that builds the bundle or records the answer, since no other code can have run in it. Code any
commit of the landing holds is its own. An answer with no build recorded stands, as refusing those would refuse every landing. It is asked
at a landing alone, since a landing is what trusts the kept answers; why the listing and the hand-in do not ask it too, no source says. A
`source-reader` answer whose recorded pages and passages still cover the note stands, once `quote-check` is answered; why is not recorded.
No escape of its own: run the check again there.

**`push_refuses`** - It asks whether each unit was answered, never whether the
answer was good, which a script cannot judge. What to do: build the bundle the line names, dispatch the check, record it. The escape is
for words that moved where no check has anything to judge, such as a renaming of every record file; it is one reason for the whole delta
and `make audit` lists it. The hand-in asks the same gate, so the same escape opens it; a hand-in onto `staging` does not ask it, the
promotion to `main` asking it once. `ENTRY_DRIFT_OK`, for modals alone, is `MODAL_ENTRY_DRIFT_CHECKED`'s.

**`answered_elsewhere_named`** - A batch frozen before `develop` took the answered text is refused on every attempt though the check is
done. Named, the lane ends that batch and forms it again on
`develop`. It looks at `develop` alone, where batches are frozen from. It looks for the record's units and not a modal's or a
translation's, a boundary no source explains. A write-up's unit is marked and its file not named, and no source says
why.

**`unowed_bundle_refused`** - Refused at the bundle, a needless check costs nothing; a question's refusal lists what is owed; a source's
names only the check and the key. `NOT_OWED_OK` is for a
backfill, an audit the GM asks for, or a source about to reach a map. `NEW` is apart from it because a source is read before its note is
written, when nothing can be owed yet. The MANIFEST carries the reason. The code falls short: neither reason reaches the logs that `make
audit` reads.

**`owed_notes_only`** - One changed note does not put a question's others in doubt. Where the unfootnoted reading is owed the bundle holds
the whole question, since that reading is of every block. `NOTES=` names the notes the bundle holds: one that is not owed is built
without an escape wherever the question owes a `quote-check` on anything. Where the question owes none, the bundle is refused whatever
`NOTES=` names, and `NOT_OWED_OK="<why>"` opens it. Why what is owed is asked of the question, and not of each note named, no source
says.

**`stale_tree_bundle_refused`** - A check would judge text `develop` has replaced, and its answer would have to be asked for again. Both
halves are asked because a tree's own edits to a file `develop` never touched are its work, and a tree that took `develop`'s words another
way is not behind. The bundle is
removed so that a half-made one cannot be dispatched. With no `develop`, or no common base, nothing is asked. `make modal-bundle` is not covered,
a boundary no source explains.

**`unowed_dispatch_refused`** - A bundle can be older than the delta or built for another check, so the dispatch is asked again. What the
MANIFEST lists as owed decides; one with no such list is to be built again. `record-style` passes. A MANIFEST that cannot be read passes
too, for a reason no source gives. The escape is for a check the GM asks for or a backfill, on a bundle built for something else.

**`bundle_not_repository`** - Opening one file under `research/` attaches every `CLAUDE.md` above it, about 28,400 tokens, 55 to 65% of a
check's peak context (measured). It covers the agents whose contract reads a bundle, by name, and a path under `research/`; a dispatch
that names only a web page passes. A file the bundle lacks is added with `EXTRA="<path>"` on `make check-bundle`; the escape is for what
cannot be bundled.

**`task_boxes`** - A step that someone must remember is sometimes missed, so it is made a shape that a test can see. The last two boxes are asked
of the features filed since each was added. A task with no `research:` line is older than the rule and is not judged.

**`box_none_owed`** - With no form for it, three tasks closed on 2026-12-24 said in their own words why a check did not run, and the scan of
the whole tree stayed red on them. A tick would say that the check ran. The answer counts for its own box and for no other on the line. In
two of the three, a check that was owed had been put in the same words as one that was not, so the reason is read by whoever reviews the task: no tool
compares it with `make record-owed`, whose answer moves with the merge base.
