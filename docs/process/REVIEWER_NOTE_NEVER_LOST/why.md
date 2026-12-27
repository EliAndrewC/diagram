The notes were weeks of the GM's messages, long enough that much of what they ask for could be forgotten before a decision took it up.
So each item is counted until something answers it, and the count can be audited.

- `every_item_ledgered`: an item is a quoted passage, so that each concern is counted by itself. A section quoting nothing is an item too,
  so that only the title and the text under it stand outside every item.
  - The id is written in the notes, because a position in the file moves when a passage is added to an earlier message.
  - An item kept outside the notes is found by its row alone. No source says why no id is written in the file that holds it.
- `row_never_removed`: a row taken out would lose its item in silence. Deleting the notes and the ledger together reports every row gone.
  The ledger is compared with the branch's base, or at a filing with `staging`; with no ledger at the base, nothing is compared.
- `marks_in_shared_store`: a mark says how far the work on a note has come, which is no part of the work: the GM calls it metadata that
  should not make checked-in files (`F530/request.md`, 3:09 PM). In the shared directory a mark is seen by every session at once, and
  setting it needs no commit or landing.
  - Outside git nothing keeps an old version, so the store keeps every line itself. The lock lets two sessions write at once.
  - A line cut short by a stopped writer is passed over and counted, because a store never rewritten could not be mended.
  - Leaving `full` or `unmeasured` needs a reason, because there a note that was answered becomes unanswered again.
  - Evidence that nobody can find shows nothing, so it is refused when the mark is set. A file that moved later is followed through git.
- `pointer_names_the_note`: a reader of a decision sees which note it answers without the store. Many `RN-` numbers in those files only
  mention a note, so only the fixed words count. A mismatch is listed and not refused, since either half may be written first.
- `asked_at_filing`: the coordinating session's own filings reach `develop` with no batch gate, so the filing is where their notes are
  checked.
  - What is judged is the commit `staging` would take, after any feature directory is held back. A note pointing into a held directory
    is held with it, and the next filing takes both.
  - A change to a file that a note points at can leave the note pointing at nothing, which would refuse every batch after it. There the
    filing is refused only for what it brings: a fault already on `staging` is refused there whatever this filing does, and the filing may
    be its cure. Where the notes or the ledger change, they are judged whole.
  - A changed part of the notes is refused too where the merge by item would not keep it as it stands, such as an id written twice. Left
    to the promotion, that fault would be found only after a whole run.
- `one_place_for_notes`: a note written elsewhere would meet none of these refusals.
- `coverage_judged_when_asked`: the check gives a note a second reading by someone who did not set the mark. It is informal by the
  GM's word (`F479/request.md`, "The GM's request"), so nothing waits for it. Its size of 8 items is a GUESS, sized by
  the code's own comment to fit one agent's context; no other was tried.
  - No source says what is done on a `MISSED` or a `PARTIAL`. The session may set another mark, by `marks_in_shared_store`.
  - A ruling names the mark it judged. Once the note has a newer mark, the ruling no longer counts, since it speaks of other evidence.
- `measurement_units_named`: a unit's raw files can run to hundreds of kilobytes, and the decision and its `measurements.jsonl` already say
  what each unit shows, which is what an item is ruled against. The units are named so that the agent knows they exist.
  - `refs.json` lists the files that cite the decision, not what it decided. Two of them were 33,542 of the 218,587 bytes of a bundle
    of four notes.
